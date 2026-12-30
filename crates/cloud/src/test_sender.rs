//! A sender over `TcpStream` for tests (ADR-0012): it implements `HttpSender`
//! for plain `http://` URLs, so the tests of WebDAV against `rclone`, of the
//! fake provider servers and of the CLI need neither `ureq` nor TLS. It keeps
//! the promises of the `http` module except https: TLS is tested with the
//! real senders. Compiled for the tests of this crate and, through the
//! `test-sender` feature, for the tests of other crates; never for a release.
//!
//! HTTP/1.1 as far as a client needs it: every request asks the server to
//! close the connection, answers may be framed by `Content-Length`, chunks or
//! the close, interim 1xx answers are skipped and malformed answers are
//! `InvalidData`.

use crate::http::HttpSender;
use crate::webdav_protocol::{Body, HttpAnswer, HttpRequest};
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::time::Duration;

/// Redirects followed per request, as in `UreqSender`.
const MAX_REDIRECTS: usize = 10;
/// The longest line of an answer's head; more is malformed.
const MAX_LINE: u64 = 64 * 1024;

/// Sends over plain TCP. An https URL is `Unsupported`, any other that is no
/// `http://` URL `InvalidInput`.
pub struct TcpSender {
    connect_timeout: Duration,
    answer_timeout: Duration,
}

impl TcpSender {
    /// With the timeouts of the interface: 10 s to connect, 30 s for the
    /// answer to begin.
    pub fn new() -> Self {
        Self::with_timeouts(Duration::from_secs(10), Duration::from_secs(30))
    }

    /// `answer` also bounds every silence while the body is read, which is
    /// how a transfer that makes progress has no limit.
    pub fn with_timeouts(connect: Duration, answer: Duration) -> Self {
        Self {
            connect_timeout: connect,
            answer_timeout: answer,
        }
    }

    fn exchange(
        &self,
        method: &str,
        url: &str,
        headers: &[(&'static str, String)],
        body: &[u8],
    ) -> io::Result<HttpAnswer> {
        let (authority, path) = split(url)?;
        let stream = self.connect(&authority)?;
        stream.set_read_timeout(Some(self.answer_timeout))?;
        stream.set_write_timeout(Some(self.answer_timeout))?;

        let mut head =
            format!("{method} {path} HTTP/1.1\r\nHost: {authority}\r\nConnection: close\r\n");
        for (name, value) in headers {
            head += &format!("{name}: {value}\r\n");
        }
        if !body.is_empty() || matches!(method, "POST" | "PUT" | "PATCH") {
            head += &format!("Content-Length: {}\r\n", body.len());
        }
        head += "\r\n";
        let mut writer = &stream;
        writer.write_all(head.as_bytes())?;
        writer.write_all(body)?;

        let mut reader = BufReader::new(Patient(stream));
        let (status, headers) = loop {
            let (status, headers) = read_head(&mut reader)?;
            if !(100..200).contains(&status) || status == 101 {
                break (status, headers);
            }
        };
        let framing = framing(method, status, &headers)?;
        Ok(HttpAnswer {
            status,
            headers,
            body: Body::new(BodyReader { reader, framing }),
        })
    }

    fn connect(&self, authority: &str) -> io::Result<TcpStream> {
        let target = if has_port(authority) {
            authority.to_owned()
        } else {
            format!("{authority}:80")
        };
        let mut last = io::Error::new(io::ErrorKind::NotFound, format!("no address for {target}"));
        for addr in target.to_socket_addrs()? {
            match TcpStream::connect_timeout(&addr, self.connect_timeout) {
                Ok(stream) => return Ok(stream),
                Err(error) => last = error,
            }
        }
        Err(last)
    }
}

impl Default for TcpSender {
    fn default() -> Self {
        Self::new()
    }
}

impl HttpSender for TcpSender {
    fn send(&self, request: &HttpRequest) -> io::Result<HttpAnswer> {
        let mut method = request.method;
        let mut url = request.url.clone();
        let mut headers = request.headers.clone();
        let mut body = request.body.clone();
        let mut hops = 0;
        loop {
            let answer = self.exchange(method, &url, &headers, &body)?;
            let location = answer.header("location").map(str::to_owned);
            let Some(location) = location.filter(|_| {
                request.follow_redirects && matches!(answer.status, 301 | 302 | 303 | 307 | 308)
            }) else {
                return Ok(answer);
            };
            // Past the limit the redirect itself is the answer.
            if hops == MAX_REDIRECTS {
                return Ok(answer);
            }
            hops += 1;
            let next = resolve(&url, &location);
            if !split(&next)?.0.eq_ignore_ascii_case(&split(&url)?.0) {
                headers.retain(|(name, _)| !name.eq_ignore_ascii_case("authorization"));
            }
            if !matches!(answer.status, 307 | 308) {
                method = "GET";
                body.clear();
                headers.retain(|(name, _)| !name.to_ascii_lowercase().starts_with("content-"));
            }
            url = next;
        }
    }
}

/// The authority and the path with its query of an `http://` URL.
fn split(url: &str) -> io::Result<(String, String)> {
    let scheme = url.split_once("://").map(|(scheme, _)| scheme);
    let rest = match scheme {
        Some(s) if s.eq_ignore_ascii_case("http") => &url[s.len() + 3..],
        Some(s) if s.eq_ignore_ascii_case("https") => {
            return Err(io::Error::new(
                io::ErrorKind::Unsupported,
                "the test sender speaks plain http only",
            ));
        }
        _ => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("{url:?} is not an http URL"),
            ));
        }
    };
    let rest = rest.split('#').next().unwrap_or_default();
    let end = rest.find(['/', '?']).unwrap_or(rest.len());
    let (authority, tail) = rest.split_at(end);
    let path = if tail.starts_with('/') {
        tail.to_owned()
    } else {
        format!("/{tail}")
    };
    Ok((authority.to_owned(), path))
}

fn has_port(authority: &str) -> bool {
    authority
        .rsplit_once(':')
        .is_some_and(|(_, port)| !port.is_empty() && port.bytes().all(|c| c.is_ascii_digit()))
}

/// The URL `location` means in an answer from `base`: absolute, absolute
/// path or relative to the folder of `base`.
fn resolve(base: &str, location: &str) -> String {
    if location.contains("://") {
        return location.to_owned();
    }
    let origin_end = base.find("://").map_or(0, |i| i + 3);
    let origin_end = base[origin_end..]
        .find(['/', '?'])
        .map_or(base.len(), |i| origin_end + i);
    if location.starts_with('/') {
        return format!("{}{location}", &base[..origin_end]);
    }
    let path = base[origin_end..].split(['?', '#']).next().unwrap_or("");
    let folder = &path[..path.rfind('/').map_or(0, |i| i + 1)];
    format!(
        "{}{}{}{location}",
        &base[..origin_end],
        if folder.is_empty() { "/" } else { "" },
        folder
    )
}

/// Reads and timeouts alike say `TimedOut`; Unix says `WouldBlock` for a
/// socket timeout.
struct Patient(TcpStream);

impl Read for Patient {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.0.read(buf).map_err(|error| match error.kind() {
            io::ErrorKind::WouldBlock => io::ErrorKind::TimedOut.into(),
            _ => error,
        })
    }
}

fn invalid(what: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, what.to_owned())
}

/// One line without its line ending; a close first is `UnexpectedEof`.
fn read_line(reader: &mut impl BufRead) -> io::Result<String> {
    let mut line = Vec::new();
    reader
        .by_ref()
        .take(MAX_LINE)
        .read_until(b'\n', &mut line)?;
    if line.last() != Some(&b'\n') {
        return Err(if line.len() as u64 >= MAX_LINE {
            invalid("line too long")
        } else {
            io::ErrorKind::UnexpectedEof.into()
        });
    }
    line.pop();
    if line.last() == Some(&b'\r') {
        line.pop();
    }
    String::from_utf8(line).map_err(|_| invalid("line is not UTF-8"))
}

/// The status line and headers of one answer, interim or not.
fn read_head(reader: &mut impl BufRead) -> io::Result<(u16, Vec<(String, String)>)> {
    let line = read_line(reader)?;
    let mut parts = line.splitn(3, ' ');
    let version = parts.next().unwrap_or_default();
    let status = parts.next().unwrap_or_default();
    if !version.starts_with("HTTP/1.") || status.len() != 3 {
        return Err(invalid("malformed status line"));
    }
    let status: u16 = status
        .parse()
        .map_err(|_| invalid("malformed status code"))?;
    let mut headers = Vec::new();
    loop {
        let line = read_line(reader)?;
        if line.is_empty() {
            return Ok((status, headers));
        }
        let (name, value) = line
            .split_once(':')
            .ok_or_else(|| invalid("malformed header"))?;
        if name.is_empty() || name.contains(char::is_whitespace) {
            return Err(invalid("malformed header name"));
        }
        headers.push((name.to_owned(), value.trim().to_owned()));
    }
}

enum Framing {
    /// Bytes still to come.
    Length(u64),
    /// Bytes left in the current chunk; `None` after the last chunk.
    Chunked(Option<u64>),
    UntilClose,
}

fn framing(method: &str, status: u16, headers: &[(String, String)]) -> io::Result<Framing> {
    if method == "HEAD" || matches!(status, 204 | 304) || (100..200).contains(&status) {
        return Ok(Framing::Length(0));
    }
    let find = |wanted: &str| {
        headers
            .iter()
            .find(|(name, _)| name.eq_ignore_ascii_case(wanted))
            .map(|(_, value)| value.as_str())
    };
    if find("transfer-encoding").is_some_and(|v| v.to_ascii_lowercase().contains("chunked")) {
        return Ok(Framing::Chunked(Some(0)));
    }
    match find("content-length") {
        Some(length) => length
            .parse()
            .map(Framing::Length)
            .map_err(|_| invalid("malformed Content-Length")),
        None => Ok(Framing::UntilClose),
    }
}

struct BodyReader {
    reader: BufReader<Patient>,
    framing: Framing,
}

impl BodyReader {
    /// Reads at most `left` bytes; a close before them is `UnexpectedEof`.
    fn read_counted(&mut self, buf: &mut [u8], left: u64) -> io::Result<usize> {
        let max = buf.len().min(usize::try_from(left).unwrap_or(usize::MAX));
        match self.reader.read(&mut buf[..max])? {
            0 => Err(io::ErrorKind::UnexpectedEof.into()),
            got => Ok(got),
        }
    }

    /// The size of the next chunk, after the previous one is over; 0 for the
    /// last, whose trailers are skipped.
    fn next_chunk(&mut self) -> io::Result<u64> {
        let line = read_line(&mut self.reader)?;
        let size = line.split(';').next().unwrap_or_default().trim();
        let size = u64::from_str_radix(size, 16).map_err(|_| invalid("malformed chunk size"))?;
        if size == 0 {
            while !read_line(&mut self.reader)?.is_empty() {}
        }
        Ok(size)
    }
}

impl Read for BodyReader {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if buf.is_empty() {
            return Ok(0);
        }
        match self.framing {
            Framing::Length(0) | Framing::Chunked(None) => Ok(0),
            Framing::Length(left) => {
                let got = self.read_counted(buf, left)?;
                self.framing = Framing::Length(left - got as u64);
                Ok(got)
            }
            Framing::UntilClose => self.reader.read(buf),
            Framing::Chunked(Some(mut left)) => {
                if left == 0 {
                    left = self.next_chunk()?;
                    if left == 0 {
                        self.framing = Framing::Chunked(None);
                        return Ok(0);
                    }
                }
                let got = self.read_counted(buf, left)?;
                left -= got as u64;
                if left == 0 && !read_line(&mut self.reader)?.is_empty() {
                    return Err(invalid("chunk is longer than its size"));
                }
                self.framing = Framing::Chunked(Some(left));
                Ok(got)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;
    use std::sync::{Arc, Mutex};
    use std::thread;

    /// A server that answers connection number `n` with `reply(n, request)`
    /// (raw bytes, then it closes) and remembers each request as text.
    struct Server {
        url: String,
        seen: Arc<Mutex<Vec<String>>>,
    }

    impl Server {
        fn start(reply: impl Fn(usize, &str) -> Vec<u8> + Send + 'static) -> Self {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let url = format!("http://{}", listener.local_addr().unwrap());
            let seen = Arc::new(Mutex::new(Vec::new()));
            let log = Arc::clone(&seen);
            thread::spawn(move || {
                for (n, stream) in listener.incoming().flatten().enumerate() {
                    let request = read_request(&stream);
                    let answer = reply(n, &request);
                    log.lock().unwrap().push(request);
                    let mut stream = stream;
                    let _ = stream.write_all(&answer);
                }
            });
            Self { url, seen }
        }

        /// Answers every connection with `bytes`.
        fn always(bytes: &'static str) -> Self {
            Self::start(move |_, _| bytes.as_bytes().to_vec())
        }

        fn request(&self, n: usize) -> String {
            self.seen.lock().unwrap()[n].clone()
        }
    }

    /// The head and the `Content-Length` body of a request.
    fn read_request(stream: &TcpStream) -> String {
        let mut reader = BufReader::new(stream);
        let mut text = String::new();
        let mut length = 0;
        loop {
            let mut line = String::new();
            if reader.read_line(&mut line).unwrap_or(0) == 0 {
                break;
            }
            if let Some(value) = line.to_ascii_lowercase().strip_prefix("content-length:") {
                length = value.trim().parse().unwrap();
            }
            let end = line == "\r\n";
            text += &line;
            if end {
                break;
            }
        }
        let mut body = vec![0; length];
        reader.read_exact(&mut body).unwrap();
        text + &String::from_utf8_lossy(&body)
    }

    fn get(url: &str) -> HttpRequest {
        HttpRequest {
            method: "GET",
            url: url.to_owned(),
            headers: Vec::new(),
            body: Vec::new(),
            follow_redirects: false,
        }
    }

    fn following(url: &str) -> HttpRequest {
        HttpRequest {
            follow_redirects: true,
            ..get(url)
        }
    }

    fn fetch(request: &HttpRequest) -> io::Result<(u16, String)> {
        let answer = TcpSender::new().send(request)?;
        let status = answer.status;
        Ok((status, answer.body.into_text()?))
    }

    #[test]
    fn sends_the_request_as_given() {
        let server = Server::always("HTTP/1.1 207 Multi-Status\r\nContent-Length: 0\r\n\r\n");
        let request = HttpRequest {
            method: "PROPFIND",
            url: format!("{}/a%20b?x=1#frag", server.url),
            headers: vec![
                ("Depth", "1".into()),
                ("Authorization", "Basic eA==".into()),
            ],
            body: b"<xml/>".to_vec(),
            follow_redirects: false,
        };
        let answer = TcpSender::new().send(&request).unwrap();
        assert_eq!(answer.status, 207);
        let authority = server.url.strip_prefix("http://").unwrap();
        assert_eq!(
            server.request(0),
            format!(
                "PROPFIND /a%20b?x=1 HTTP/1.1\r\nHost: {authority}\r\nConnection: close\r\n\
                 Depth: 1\r\nAuthorization: Basic eA==\r\nContent-Length: 6\r\n\r\n<xml/>"
            )
        );
    }

    #[test]
    fn a_get_without_a_body_has_no_content_length_and_a_query_gets_a_path() {
        let server = Server::always("HTTP/1.1 200 OK\r\nContent-Length: 0\r\n\r\n");
        fetch(&get(&format!("{}?q=1", server.url))).unwrap();
        let request = server.request(0);
        assert!(request.starts_with("GET /?q=1 HTTP/1.1\r\n"), "{request}");
        assert!(!request.contains("Content-Length"));
    }

    #[test]
    fn reads_a_body_by_content_length_and_leaves_what_follows() {
        let server = Server::always("HTTP/1.1 200 OK\r\nContent-Length: 5\r\n\r\nhello world");
        assert_eq!(fetch(&get(&server.url)).unwrap(), (200, "hello".into()));
    }

    #[test]
    fn reads_a_chunked_body_with_extensions_and_trailers() {
        let server = Server::always(
            "HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n\
             5\r\nhello\r\n7;ext=1\r\n, world\r\nA\r\n0123456789\r\n0\r\nX-Trailer: 1\r\n\r\nignored",
        );
        assert_eq!(
            fetch(&get(&server.url)).unwrap(),
            (200, "hello, world0123456789".into())
        );
    }

    #[test]
    fn reads_a_body_until_the_close() {
        let server = Server::always("HTTP/1.0 200 OK\r\nX: y\r\n\r\nall of it");
        assert_eq!(fetch(&get(&server.url)).unwrap(), (200, "all of it".into()));
    }

    #[test]
    fn answers_without_a_body_have_none_whatever_they_claim() {
        let server = Server::always("HTTP/1.1 304 Not Modified\r\nContent-Length: 10\r\n\r\n");
        assert_eq!(fetch(&get(&server.url)).unwrap(), (304, String::new()));
        let server = Server::always("HTTP/1.1 204 No Content\r\n\r\n");
        assert_eq!(fetch(&get(&server.url)).unwrap(), (204, String::new()));
        let server = Server::always("HTTP/1.1 200 OK\r\nContent-Length: 10\r\n\r\n");
        let head = HttpRequest {
            method: "HEAD",
            ..get(&server.url)
        };
        let answer = TcpSender::new().send(&head).unwrap();
        assert_eq!(answer.header("content-length"), Some("10"));
        assert_eq!(answer.body.into_text().unwrap(), "");
    }

    #[test]
    fn skips_interim_answers() {
        let server = Server::always(
            "HTTP/1.1 100 Continue\r\n\r\nHTTP/1.1 103 Early Hints\r\nLink: x\r\n\r\n\
             HTTP/1.1 201 Created\r\nContent-Length: 2\r\n\r\nok",
        );
        let answer = TcpSender::new().send(&get(&server.url)).unwrap();
        assert_eq!(answer.status, 201);
        assert_eq!(answer.header("Link"), None);
        assert_eq!(answer.body.into_text().unwrap(), "ok");
    }

    #[test]
    fn headers_keep_their_names_and_trim_values() {
        let server = Server::always("HTTP/1.1 200 OK\nETag:   \"v1\"  \nContent-Length: 0\n\n");
        let answer = TcpSender::new().send(&get(&server.url)).unwrap();
        assert!(answer.headers.contains(&("ETag".into(), "\"v1\"".into())));
        assert_eq!(answer.header("etag"), Some("\"v1\""));
    }

    #[test]
    fn a_redirect_is_the_answer_unless_followed() {
        let server =
            Server::always("HTTP/1.1 302 Found\r\nLocation: /next\r\nContent-Length: 0\r\n\r\n");
        let answer = TcpSender::new().send(&get(&server.url)).unwrap();
        assert_eq!(answer.status, 302);
        assert_eq!(answer.header("location"), Some("/next"));
        assert_eq!(server.seen.lock().unwrap().len(), 1);
    }

    #[test]
    fn followed_redirects_go_to_absolute_rooted_and_relative_locations() {
        let server = Server::start(|n, _| match n {
            0 => b"HTTP/1.1 301 Moved\r\nLocation: /a/b?x=1\r\nContent-Length: 0\r\n\r\n".to_vec(),
            1 => b"HTTP/1.1 302 Found\r\nLocation: c\r\nContent-Length: 0\r\n\r\n".to_vec(),
            _ => b"HTTP/1.1 200 OK\r\nContent-Length: 4\r\n\r\ndone".to_vec(),
        });
        assert_eq!(
            fetch(&following(&server.url)).unwrap(),
            (200, "done".into())
        );
        let paths: Vec<_> = (0..3)
            .map(|n| server.request(n).lines().next().unwrap().to_owned())
            .collect();
        assert_eq!(
            paths,
            [
                "GET / HTTP/1.1",
                "GET /a/b?x=1 HTTP/1.1",
                "GET /a/c HTTP/1.1"
            ]
        );
    }

    #[test]
    fn a_303_becomes_a_get_but_a_307_keeps_method_and_body() {
        for (status, method, body) in [(303, "GET", false), (307, "PUT", true)] {
            let server = Server::start(move |n, _| match n {
                0 => {
                    format!("HTTP/1.1 {status} X\r\nLocation: /there\r\nContent-Length: 0\r\n\r\n")
                        .into_bytes()
                }
                _ => b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\n\r\n".to_vec(),
            });
            let request = HttpRequest {
                method: "PUT",
                headers: vec![("Content-Type", "text/plain".into())],
                body: b"data".to_vec(),
                ..following(&server.url)
            };
            fetch(&request).unwrap();
            let second = server.request(1);
            assert!(second.starts_with(&format!("{method} /there ")), "{second}");
            assert_eq!(second.ends_with("data"), body, "{second}");
            assert_eq!(second.contains("Content-Type"), body, "{second}");
        }
    }

    #[test]
    fn authorization_goes_along_on_the_same_host_but_not_to_another() {
        let other = Server::always("HTTP/1.1 200 OK\r\nContent-Length: 0\r\n\r\n");
        let target = format!("{}/x", other.url);
        let server = Server::start(move |n, _| match n {
            0 => b"HTTP/1.1 302 Found\r\nLocation: /same\r\nContent-Length: 0\r\n\r\n".to_vec(),
            1 => format!("HTTP/1.1 302 Found\r\nLocation: {target}\r\nContent-Length: 0\r\n\r\n")
                .into_bytes(),
            _ => unreachable!(),
        });
        let request = HttpRequest {
            headers: vec![
                ("Authorization", "Basic eA==".into()),
                ("Accept", "*/*".into()),
            ],
            ..following(&server.url)
        };
        assert_eq!(fetch(&request).unwrap().0, 200);
        assert!(server.request(1).contains("Authorization: Basic eA=="));
        let arrived = other.request(0);
        assert!(
            !arrived.to_ascii_lowercase().contains("authorization"),
            "{arrived}"
        );
        assert!(arrived.contains("Accept: */*"), "{arrived}");
    }

    #[test]
    fn a_loop_of_redirects_ends_with_the_last_redirect() {
        let server =
            Server::always("HTTP/1.1 302 Found\r\nLocation: /\r\nContent-Length: 0\r\n\r\n");
        assert_eq!(fetch(&following(&server.url)).unwrap().0, 302);
        assert_eq!(server.seen.lock().unwrap().len(), MAX_REDIRECTS + 1);
    }

    #[test]
    fn silence_is_a_timeout() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let sender = TcpSender::with_timeouts(Duration::from_secs(5), Duration::from_millis(200));
        let error = sender.send(&get(&url)).map(|_| ()).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::TimedOut);
    }

    #[test]
    fn a_body_that_stalls_is_a_timeout_when_read() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let stalled = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            read_request(&stream);
            stream
                .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 9\r\n\r\npart")
                .unwrap();
            thread::sleep(Duration::from_millis(600));
        });
        let sender = TcpSender::with_timeouts(Duration::from_secs(5), Duration::from_millis(200));
        let answer = sender.send(&get(&url)).unwrap();
        let error = answer.body.into_bytes().unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::TimedOut);
        stalled.join().unwrap();
    }

    #[test]
    fn nobody_listening_is_refused() {
        let port = TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .port();
        let error = fetch(&get(&format!("http://127.0.0.1:{port}"))).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::ConnectionRefused);
    }

    #[test]
    fn only_http_urls_are_sent() {
        let kind = |url| fetch(&get(url)).unwrap_err().kind();
        assert_eq!(kind("https://127.0.0.1:1"), io::ErrorKind::Unsupported);
        for url in ["ftp://x", "x", ""] {
            assert_eq!(kind(url), io::ErrorKind::InvalidInput, "{url:?}");
        }
    }

    #[test]
    fn malformed_heads_are_invalid_data_and_a_close_is_an_early_end() {
        let cases = [
            ("garbage\r\n\r\n", io::ErrorKind::InvalidData),
            ("HTTP/1.1 2x0 OK\r\n\r\n", io::ErrorKind::InvalidData),
            ("HTTP/1.1 20 OK\r\n\r\n", io::ErrorKind::InvalidData),
            ("FTP/1.1 200 OK\r\n\r\n", io::ErrorKind::InvalidData),
            (
                "HTTP/1.1 200 OK\r\nno colon\r\n\r\n",
                io::ErrorKind::InvalidData,
            ),
            (
                "HTTP/1.1 200 OK\r\n: empty\r\n\r\n",
                io::ErrorKind::InvalidData,
            ),
            (
                "HTTP/1.1 200 OK\r\nContent-Length: x\r\n\r\n",
                io::ErrorKind::InvalidData,
            ),
            (
                "HTTP/1.1 200 OK\r\nContent-Length: 1",
                io::ErrorKind::UnexpectedEof,
            ),
            ("HTTP/1.1 200 OK", io::ErrorKind::UnexpectedEof),
            ("", io::ErrorKind::UnexpectedEof),
        ];
        for (reply, kind) in cases {
            let server = Server::always(reply);
            assert_eq!(
                fetch(&get(&server.url)).unwrap_err().kind(),
                kind,
                "{reply:?}"
            );
        }
    }

    #[test]
    fn a_head_longer_than_the_limit_is_invalid_data() {
        let server = Server::start(|_, _| {
            let mut reply = b"HTTP/1.1 200 OK\r\nX: ".to_vec();
            reply.resize(reply.len() + MAX_LINE as usize + 10, b'a');
            reply
        });
        let kind = fetch(&get(&server.url)).unwrap_err().kind();
        assert_eq!(kind, io::ErrorKind::InvalidData);
    }

    #[test]
    fn malformed_bodies_fail_when_read_not_when_sent() {
        let cases = [
            (
                "Content-Length: 9\r\n\r\nshort",
                io::ErrorKind::UnexpectedEof,
            ),
            (
                "Transfer-Encoding: chunked\r\n\r\nzz\r\nx\r\n",
                io::ErrorKind::InvalidData,
            ),
            (
                "Transfer-Encoding: chunked\r\n\r\n3\r\nabcde\r\n0\r\n\r\n",
                io::ErrorKind::InvalidData,
            ),
            (
                "Transfer-Encoding: chunked\r\n\r\n5\r\nabc",
                io::ErrorKind::UnexpectedEof,
            ),
            (
                "Transfer-Encoding: chunked\r\n\r\n3\r\nabc\r\n",
                io::ErrorKind::UnexpectedEof,
            ),
            (
                "Transfer-Encoding: chunked\r\n\r\n",
                io::ErrorKind::UnexpectedEof,
            ),
        ];
        for (rest, kind) in cases {
            let reply = format!("HTTP/1.1 200 OK\r\n{rest}");
            let server = Server::start(move |_, _| reply.clone().into_bytes());
            let answer = TcpSender::new().send(&get(&server.url)).unwrap();
            assert_eq!(
                answer.body.into_bytes().unwrap_err().kind(),
                kind,
                "{rest:?}"
            );
        }
    }
}
