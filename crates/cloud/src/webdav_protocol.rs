//! The WebDAV protocol (ADR-0012, ADR-0016), without any sending: which
//! request to send for connect, list, get, put and delete, and what each
//! answer means. The native WebDAV storage sends through an `HttpSender`, the
//! web app with `fetch`; both run the same `Exchange`. The request and answer
//! types are shared with the other Cloud Providers (see `http`).
//!
//! An `Exchange` is one operation: `start` gives its first request, `answer`
//! takes the status and body of the answer and gives the next request or the
//! result, and `failed` ends it when the request could not be sent at all
//! (no network, an untrusted certificate, CORS).
//!
//! Everything lives in the `penta` folder inside the Server URL, one folder in
//! it per Context (`penta/Drawings`).
//! Blobs are uploaded to a hidden temporary name and then moved into place, so
//! a half-written blob is never visible under its final name. Every request
//! carries `Authorization: Basic`, so no client ever waits for a challenge.

use crate::percent::{decode, encode};
use crate::storage::{Blob, ConnectError};
use penta_base::base64;
use penta_base::xml::{Error as XmlError, Event, Reader};
use std::io::{self, Read};

/// The folder in the Server URL that holds everything the app stores.
pub const FOLDER: &str = "penta";

/// The folder where blobs are uploaded before they are moved into place. It
/// starts with a dot, so it is no valid blob name and never listed. It is not
/// the folder of the blobs: some servers (rclone) can't list a folder while a
/// file in it is being written.
const INCOMING: &str = ".incoming";

/// A request for a client to send.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpRequest {
    pub method: &'static str,
    pub url: String,
    pub headers: Vec<(&'static str, String)>,
    pub body: Vec<u8>,
    /// Whether a redirect is followed (WebDAV) or is the answer (the OAuth
    /// providers, whose redirects lead to URLs that refuse the token).
    pub follow_redirects: bool,
}

/// What the server answered, whatever its status.
#[derive(Debug)]
pub struct HttpAnswer {
    pub status: u16,
    /// Names as the server sent them; look up with `header`.
    pub headers: Vec<(String, String)>,
    /// Read as it arrives, so a large file is never in memory whole.
    pub body: Body,
}

impl HttpAnswer {
    /// An answer without headers whose body is all there.
    pub fn new(status: u16, body: Vec<u8>) -> Self {
        Self {
            status,
            headers: Vec::new(),
            body: Body::from_bytes(body),
        }
    }

    /// The value of the header `name`, in any case.
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(n, _)| n.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.as_str())
    }
}

/// The body of an answer: bytes to read until they end.
pub struct Body(Box<dyn Read + Send>);

impl Body {
    pub fn new(reader: impl Read + Send + 'static) -> Self {
        Self(Box::new(reader))
    }

    pub fn from_bytes(bytes: Vec<u8>) -> Self {
        Self::new(io::Cursor::new(bytes))
    }

    /// Everything, in memory; for small answers.
    pub fn into_bytes(mut self) -> io::Result<Vec<u8>> {
        let mut bytes = Vec::new();
        self.read_to_end(&mut bytes)?;
        Ok(bytes)
    }

    /// Everything as UTF-8 text; anything else is `InvalidData`.
    pub fn into_text(mut self) -> io::Result<String> {
        let mut text = String::new();
        self.read_to_string(&mut text)?;
        Ok(text)
    }
}

impl Read for Body {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.0.read(buf)
    }
}

impl std::fmt::Debug for Body {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("Body").finish_non_exhaustive()
    }
}

/// Whether `url` starts with `https://`, in any case.
pub(crate) fn is_https(url: &str) -> bool {
    url.get(..8)
        .is_some_and(|scheme| scheme.eq_ignore_ascii_case("https://"))
}

/// What an operation does next.
#[derive(Debug, PartialEq, Eq)]
pub enum Turn<T> {
    Send(HttpRequest),
    Done(T),
}

/// One operation against the server, answered request by request.
pub trait Exchange {
    type Output;
    /// The first request.
    fn start(&mut self) -> HttpRequest;
    /// The next request, or the result, given the answer to the last one.
    fn answer(&mut self, answer: HttpAnswer) -> Turn<Self::Output>;
    /// The result when the last request could not be sent.
    fn failed(&mut self, error: io::Error) -> Self::Output;
}

/// The requests of one server. Holds the credentials; contacts nobody.
#[derive(Clone)]
pub struct WebDav {
    /// The Server URL, without a trailing slash.
    base: String,
    /// The URL of the `penta` folder inside it.
    parent: String,
    /// The URL of the Context's folder inside that.
    root: String,
    /// The `Authorization` header value.
    pub(crate) auth: String,
}

impl std::fmt::Debug for WebDav {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        // No credentials.
        f.debug_struct("WebDav")
            .field("root", &self.root)
            .finish_non_exhaustive()
    }
}

impl WebDav {
    /// The protocol for `url`, which must be https, for the folder of
    /// `context` ("Drawings").
    pub fn new(
        url: &str,
        username: &str,
        password: &str,
        context: &str,
    ) -> Result<Self, ConnectError> {
        if !is_https(url.trim()) {
            return Err(ConnectError::NotHttps);
        }
        Ok(Self::build(url, username, password, context))
    }

    /// For the servers of tests on localhost, which have no certificate.
    #[cfg(test)]
    pub(crate) fn new_allowing_http(
        url: &str,
        username: &str,
        password: &str,
        context: &str,
    ) -> Self {
        Self::build(url, username, password, context)
    }

    fn build(url: &str, username: &str, password: &str, context: &str) -> Self {
        let base = url.trim().trim_end_matches('/').to_owned();
        let parent = format!("{base}/{FOLDER}");
        Self {
            root: format!("{parent}/{}", encode(context)),
            parent,
            base,
            auth: basic_auth(username, password),
        }
    }

    /// Checks that the server is a WebDAV server that accepts the login, and
    /// that the Context's folder in `penta` is there, creating them if not.
    pub fn connect(&self) -> impl Exchange<Output = Result<(), ConnectError>> + use<> {
        Connect {
            dav: self.clone(),
            phase: ConnectPhase::Server,
            folder: 0,
        }
    }

    /// The blobs in the folder.
    pub fn list(&self) -> impl Exchange<Output = io::Result<Vec<Blob>>> + use<> {
        Single {
            request: Some(self.propfind(&self.root, "1")),
            read: |answer: HttpAnswer| {
                refuse(answer.status)?;
                match answer.status {
                    207 => {}
                    404 => return Ok(Vec::new()),
                    status => return Err(unexpected("PROPFIND", status)),
                }
                let xml = String::from_utf8_lossy(&answer.body.into_bytes()?).into_owned();
                parse_listing(&xml).map_err(io::Error::other)
            },
        }
    }

    /// The content of the blob `name`, to read as it arrives; none if there is
    /// no such blob.
    pub fn get(&self, name: &str) -> impl Exchange<Output = io::Result<Option<Body>>> + use<> {
        Single {
            request: Some(self.request("GET", self.url(name), &[], Vec::new())),
            read: |answer: HttpAnswer| {
                refuse(answer.status)?;
                match answer.status {
                    200..=299 => Ok(Some(answer.body)),
                    404 => Ok(None),
                    status => Err(unexpected("GET", status)),
                }
            },
        }
    }

    /// Deletes the blob `name`; fine if there is none.
    pub fn delete(&self, name: &str) -> impl Exchange<Output = io::Result<()>> + use<> {
        Single {
            request: Some(self.request("DELETE", self.url(name), &[], Vec::new())),
            read: |answer: HttpAnswer| {
                refuse(answer.status)?;
                match answer.status {
                    200..=299 | 404 => Ok(()),
                    status => Err(unexpected("DELETE", status)),
                }
            },
        }
    }

    /// Stores `data` as the blob `name`: uploads it to `temp`, a name no other
    /// upload uses, in the `.incoming` folder, then moves it over `name`.
    /// `incoming_exists` says the folder is known to be there; if not it is
    /// created first, with the Context's folder and `penta` if they are missing
    /// too: a Context added to the app after connecting has no folder yet. A
    /// failed upload deletes what it left at `temp`.
    pub fn put(
        &self,
        name: &str,
        temp: &str,
        data: Vec<u8>,
        incoming_exists: bool,
    ) -> impl Exchange<Output = io::Result<()>> + use<> {
        let incoming = format!("{}/{INCOMING}", self.root);
        Put {
            temp: format!("{incoming}/{}", encode(temp)),
            dav: self.clone(),
            destination: self.url(name),
            incoming,
            data,
            phase: if incoming_exists {
                PutPhase::Upload
            } else {
                PutPhase::MakeFolder {
                    folder: INCOMING_FOLDER,
                    made: false,
                }
            },
        }
    }

    /// The URL of the blob `name` in the folder.
    fn url(&self, name: &str) -> String {
        format!("{}/{}", self.root, encode(name))
    }

    fn request(
        &self,
        method: &'static str,
        url: String,
        headers: &[(&'static str, &str)],
        body: Vec<u8>,
    ) -> HttpRequest {
        let mut all = vec![("Authorization", self.auth.clone())];
        all.extend(headers.iter().map(|(n, v)| (*n, (*v).to_owned())));
        HttpRequest {
            method,
            url,
            headers: all,
            body,
            follow_redirects: true,
        }
    }

    fn propfind(&self, url: &str, depth: &str) -> HttpRequest {
        const WANTED: &str = r#"<?xml version="1.0"?><propfind xmlns="DAV:"><prop><resourcetype/><getcontentlength/><getetag/><getlastmodified/></prop></propfind>"#;
        self.request(
            "PROPFIND",
            url.to_owned(),
            &[("Depth", depth), ("Content-Type", "application/xml")],
            WANTED.as_bytes().to_vec(),
        )
    }

    fn mkcol(&self, url: &str) -> HttpRequest {
        self.request("MKCOL", url.to_owned(), &[], Vec::new())
    }
}

/// An operation of one request.
struct Single<T> {
    request: Option<HttpRequest>,
    read: fn(HttpAnswer) -> T,
}

impl<T: FromIoError> Exchange for Single<T> {
    type Output = T;
    fn start(&mut self) -> HttpRequest {
        self.request.take().expect("started once")
    }
    fn answer(&mut self, answer: HttpAnswer) -> Turn<T> {
        Turn::Done((self.read)(answer))
    }
    fn failed(&mut self, error: io::Error) -> T {
        T::from_io_error(error)
    }
}

/// A result that can be made from a failure to send.
trait FromIoError {
    fn from_io_error(error: io::Error) -> Self;
}

impl<T> FromIoError for io::Result<T> {
    fn from_io_error(error: io::Error) -> Self {
        Err(error)
    }
}

enum ConnectPhase {
    Server,
    Folder,
    MakeFolder,
}

struct Connect {
    dav: WebDav,
    phase: ConnectPhase,
    /// Which of the folders to make sure of the phase is about.
    folder: usize,
}

impl Connect {
    /// Makes sure of the folders in turn: `penta`, then the Context's inside it.
    fn folder_url(&self) -> &str {
        [&self.dav.parent, &self.dav.root][self.folder]
    }

    /// The folder is there: on to the next, or done.
    fn found(&mut self) -> Turn<Result<(), ConnectError>> {
        self.phase = ConnectPhase::Folder;
        self.folder += 1;
        if self.folder < 2 {
            Turn::Send(self.dav.propfind(self.folder_url(), "0"))
        } else {
            Turn::Done(Ok(()))
        }
    }
}

impl Exchange for Connect {
    type Output = Result<(), ConnectError>;

    fn start(&mut self) -> HttpRequest {
        // The URL itself must be a WebDAV collection.
        self.dav.propfind(&self.dav.base, "0")
    }

    fn answer(&mut self, answer: HttpAnswer) -> Turn<Self::Output> {
        let status = answer.status;
        let fail = |error| Turn::Done(Err(error));
        if status == 401 {
            return fail(ConnectError::WrongCredentials);
        }
        match self.phase {
            ConnectPhase::Server => match status {
                207 => {
                    // Its folders are there, or are created now.
                    self.phase = ConnectPhase::Folder;
                    Turn::Send(self.dav.propfind(self.folder_url(), "0"))
                }
                500..=599 => fail(ConnectError::Unreachable),
                _ => fail(ConnectError::NotWebDav),
            },
            ConnectPhase::Folder => match status {
                207 => self.found(),
                404 => {
                    self.phase = ConnectPhase::MakeFolder;
                    Turn::Send(self.dav.mkcol(self.folder_url()))
                }
                507 => fail(ConnectError::Unreachable),
                _ => fail(ConnectError::NotWebDav),
            },
            ConnectPhase::MakeFolder => match status {
                // 405: it exists already.
                200..=299 | 405 => self.found(),
                _ => fail(ConnectError::NotWebDav),
            },
        }
    }

    fn failed(&mut self, _: io::Error) -> Self::Output {
        Err(match self.phase {
            ConnectPhase::MakeFolder => ConnectError::NotWebDav,
            _ => ConnectError::Unreachable,
        })
    }
}

/// The folders a put may make, each in the one before: `penta`, the
/// Context's folder and its `.incoming` folder.
const INCOMING_FOLDER: usize = 2;

enum PutPhase {
    /// Making the folder of that index; `made` says a folder was made, after
    /// which a missing parent (409) means it isn't coming back.
    MakeFolder {
        folder: usize,
        made: bool,
    },
    Upload,
    Move,
    /// Deleting the temporary blob after the error.
    Clean(io::Error),
}

struct Put {
    dav: WebDav,
    incoming: String,
    temp: String,
    destination: String,
    data: Vec<u8>,
    phase: PutPhase,
}

impl Put {
    fn make_folder(&mut self, folder: usize, made: bool) -> HttpRequest {
        self.phase = PutPhase::MakeFolder { folder, made };
        let url = [&self.dav.parent, &self.dav.root, &self.incoming][folder];
        self.dav.mkcol(url)
    }

    fn upload(&mut self) -> HttpRequest {
        self.phase = PutPhase::Upload;
        let data = std::mem::take(&mut self.data);
        self.dav.request("PUT", self.temp.clone(), &[], data)
    }

    fn clean(&mut self, error: io::Error) -> Turn<io::Result<()>> {
        let delete = self
            .dav
            .request("DELETE", self.temp.clone(), &[], Vec::new());
        self.phase = PutPhase::Clean(error);
        Turn::Send(delete)
    }
}

impl Exchange for Put {
    type Output = io::Result<()>;

    fn start(&mut self) -> HttpRequest {
        match self.phase {
            PutPhase::MakeFolder { folder, made } => self.make_folder(folder, made),
            _ => self.upload(),
        }
    }

    fn answer(&mut self, answer: HttpAnswer) -> Turn<Self::Output> {
        let status = answer.status;
        let refused = refuse(status);
        match std::mem::replace(&mut self.phase, PutPhase::Upload) {
            PutPhase::MakeFolder { folder, made } => match (refused, status) {
                (Err(error), _) => Turn::Done(Err(error)),
                // 405: it exists already.
                (_, 200..=299 | 405) if folder == INCOMING_FOLDER => Turn::Send(self.upload()),
                (_, 200..=299 | 405) => Turn::Send(self.make_folder(folder + 1, true)),
                // 409: the folder above is missing.
                (_, 409) if folder > 0 && !made => Turn::Send(self.make_folder(folder - 1, false)),
                _ => Turn::Done(Err(unexpected("MKCOL", status))),
            },
            PutPhase::Upload => match (refused, status) {
                (Err(error), _) => self.clean(error),
                (_, 200..=299) => {
                    self.phase = PutPhase::Move;
                    let headers = [("Destination", &*self.destination), ("Overwrite", "T")];
                    Turn::Send(
                        self.dav
                            .request("MOVE", self.temp.clone(), &headers, Vec::new()),
                    )
                }
                _ => self.clean(unexpected("PUT", status)),
            },
            PutPhase::Move => match (refused, status) {
                (Err(error), _) => self.clean(error),
                (_, 200..=299) => Turn::Done(Ok(())),
                _ => self.clean(unexpected("MOVE", status)),
            },
            PutPhase::Clean(error) => Turn::Done(Err(error)),
        }
    }

    fn failed(&mut self, error: io::Error) -> Self::Output {
        // The upload failed; so would the cleaning up. Report the first error.
        match std::mem::replace(&mut self.phase, PutPhase::Upload) {
            PutPhase::Clean(first) => Err(first),
            _ => Err(error),
        }
    }
}

/// The errors every request shares: 401 is `PermissionDenied`, and 507
/// Insufficient Storage is `StorageFull`.
pub(crate) fn refuse(status: u16) -> io::Result<()> {
    match status {
        401 => Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "401 Unauthorized",
        )),
        507 => Err(io::Error::new(
            io::ErrorKind::StorageFull,
            "507 Insufficient Storage",
        )),
        _ => Ok(()),
    }
}

fn unexpected(method: &str, status: u16) -> io::Error {
    io::Error::other(format!("{method} answered with status {status}"))
}

/// The blobs in a `PROPFIND` answer: its files, but no directories (the
/// listed one included) and no hidden files. The marker is the ETag, or the
/// modified time and size for a server without ETags.
pub(crate) fn parse_listing(xml: &str) -> Result<Vec<Blob>, XmlError> {
    #[derive(PartialEq, Clone, Copy)]
    enum Reading {
        Nothing,
        Href,
        Length,
        Etag,
        Modified,
    }
    #[derive(Default)]
    struct Entry {
        href: String,
        size: String,
        etag: String,
        modified: String,
        is_dir: bool,
    }
    let mut blobs = Vec::new();
    let mut entry = Entry::default();
    let mut reading = Reading::Nothing;
    let mut text = String::new();
    for event in Reader::new(xml) {
        match event? {
            Event::Start(tag) | Event::Empty(tag) => {
                let started = match tag.name.local() {
                    "response" => {
                        entry = Entry::default();
                        None
                    }
                    "href" => Some(Reading::Href),
                    "getcontentlength" => Some(Reading::Length),
                    "getetag" => Some(Reading::Etag),
                    "getlastmodified" => Some(Reading::Modified),
                    "collection" => {
                        entry.is_dir = true;
                        None
                    }
                    _ => None,
                };
                if let Some(started) = started {
                    (reading, text) = (started, String::new());
                }
            }
            Event::Text(t) | Event::CData(t) if reading != Reading::Nothing => text.push_str(t),
            Event::Char(c) if reading != Reading::Nothing => text.push(c),
            Event::End(name) => match name.local() {
                "href" | "getcontentlength" | "getetag" | "getlastmodified" => {
                    // A missing value (a 404 `propstat`) stays as it was.
                    let value = text.trim().to_owned();
                    match reading {
                        Reading::Href => entry.href = decode(&value),
                        Reading::Length => entry.size = value,
                        Reading::Etag => entry.etag = value,
                        Reading::Modified => entry.modified = value,
                        Reading::Nothing => {}
                    }
                    reading = Reading::Nothing;
                }
                "response" => {
                    let href = entry.href.trim_end_matches('/');
                    let name = href.rsplit('/').next().unwrap_or("");
                    if !entry.is_dir && !name.is_empty() && !name.starts_with('.') {
                        let marker = if entry.etag.is_empty() {
                            format!("{}-{}", entry.modified, entry.size)
                        } else {
                            entry.etag.clone()
                        };
                        blobs.push(Blob {
                            name: name.to_owned(),
                            marker,
                        });
                    }
                }
                _ => {}
            },
            _ => {}
        }
    }
    Ok(blobs)
}

/// The `Authorization` header value for Basic auth (RFC 7617).
pub(crate) fn basic_auth(username: &str, password: &str) -> String {
    format!(
        "Basic {}",
        base64::encode(format!("{username}:{password}").as_bytes())
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const AUTH: &str = "Basic dTpw";

    fn dav() -> WebDav {
        WebDav::new(" https://host/dav/ ", "u", "p", "Drawings").unwrap()
    }

    /// An answer to give more than once.
    #[derive(Clone)]
    struct Canned(u16, String);

    impl From<Canned> for HttpAnswer {
        fn from(Canned(status, body): Canned) -> Self {
            HttpAnswer::new(status, body.into_bytes())
        }
    }

    fn answer(status: u16, body: &str) -> Canned {
        Canned(status, body.to_owned())
    }

    /// The method and URL of a request, and that it carries the login.
    fn line(request: &HttpRequest) -> String {
        assert_eq!(request.headers[0], ("Authorization", AUTH.to_owned()));
        format!("{} {}", request.method, request.url)
    }

    /// Runs `exchange` against the canned `answers`, returning the requests
    /// sent and the result.
    fn run<E: Exchange>(mut exchange: E, answers: &[Canned]) -> (Vec<String>, E::Output) {
        let mut sent = vec![line(&exchange.start())];
        for given in answers {
            match exchange.answer(given.clone().into()) {
                Turn::Send(request) => sent.push(line(&request)),
                Turn::Done(output) => return (sent, output),
            }
        }
        panic!("still asking after {sent:?}");
    }

    #[test]
    fn only_https_urls_are_taken() {
        for url in ["http://x", "x", "ftp://x", "", "https:/x"] {
            assert_eq!(
                WebDav::new(url, "u", "p", "Drawings").unwrap_err(),
                ConnectError::NotHttps,
                "{url:?}"
            );
        }
        assert!(WebDav::new("HTTPS://x", "u", "p", "Drawings").is_ok());
    }

    #[test]
    fn connecting_checks_the_server_then_finds_the_folder() {
        let answers = [answer(207, ""), answer(207, ""), answer(207, "")];
        let (sent, result) = run(dav().connect(), &answers);
        assert_eq!(
            sent,
            [
                "PROPFIND https://host/dav",
                "PROPFIND https://host/dav/penta",
                "PROPFIND https://host/dav/penta/Drawings"
            ]
        );
        assert_eq!(result, Ok(()));
    }

    #[test]
    fn connecting_creates_a_missing_folder() {
        let answers = [
            answer(207, ""),
            answer(404, ""),
            answer(201, ""),
            answer(404, ""),
            answer(201, ""),
        ];
        let (sent, result) = run(dav().connect(), &answers);
        assert_eq!(sent[2], "MKCOL https://host/dav/penta");
        assert_eq!(sent[3], "PROPFIND https://host/dav/penta/Drawings");
        assert_eq!(sent[4], "MKCOL https://host/dav/penta/Drawings");
        assert_eq!(result, Ok(()));

        // `penta` exists already (405), and so does the Context's folder.
        let answers = [
            answer(207, ""),
            answer(404, ""),
            answer(405, ""),
            answer(404, ""),
            answer(405, ""),
        ];
        assert_eq!(run(dav().connect(), &answers).1, Ok(()));
    }

    #[test]
    fn connecting_names_what_is_wrong() {
        let first = |status| run(dav().connect(), &[answer(status, "")]).1;
        assert_eq!(first(401), Err(ConnectError::WrongCredentials));
        assert_eq!(first(200), Err(ConnectError::NotWebDav));
        assert_eq!(first(404), Err(ConnectError::NotWebDav));
        assert_eq!(first(503), Err(ConnectError::Unreachable));

        let second = |status| run(dav().connect(), &[answer(207, ""), answer(status, "")]).1;
        assert_eq!(second(403), Err(ConnectError::NotWebDav));

        let made = run(
            dav().connect(),
            &[answer(207, ""), answer(404, ""), answer(403, "")],
        );
        assert_eq!(made.1, Err(ConnectError::NotWebDav));
    }

    #[test]
    fn connecting_without_an_answer_is_unreachable() {
        let mut connect = dav().connect();
        connect.start();
        let error = io::Error::other("offline");
        assert_eq!(connect.failed(error), Err(ConnectError::Unreachable));
    }

    #[test]
    fn listing_asks_for_depth_one_and_reads_the_answer() {
        let mut list = dav().list();
        let request = list.start();
        assert_eq!(line(&request), "PROPFIND https://host/dav/penta/Drawings");
        assert!(request.headers.contains(&("Depth", "1".to_owned())));
        let xml = r#"<D:multistatus xmlns:D="DAV:"><D:response><D:href>/a</D:href>
            <D:propstat><D:prop><D:getetag>"e"</D:getetag></D:prop></D:propstat></D:response></D:multistatus>"#;
        let Turn::Done(Ok(blobs)) = list.answer(answer(207, xml).into()) else {
            panic!("not done");
        };
        assert_eq!(
            blobs,
            [Blob {
                name: "a".into(),
                marker: "\"e\"".into()
            }]
        );
    }

    #[test]
    fn listing_a_missing_folder_is_empty_and_problems_are_errors() {
        assert!(run(dav().list(), &[answer(404, "")]).1.unwrap().is_empty());
        let kind = |status| {
            run(dav().list(), &[answer(status, "")])
                .1
                .unwrap_err()
                .kind()
        };
        assert_eq!(kind(401), io::ErrorKind::PermissionDenied);
        assert_eq!(kind(507), io::ErrorKind::StorageFull);
        assert_eq!(kind(500), io::ErrorKind::Other);
    }

    #[test]
    fn getting_gives_the_body_none_or_an_error() {
        let (sent, result) = run(dav().get("a b"), &[answer(200, "hi")]);
        assert_eq!(sent, ["GET https://host/dav/penta/Drawings/a%20b"]);
        assert_eq!(result.unwrap().unwrap().into_bytes().unwrap(), b"hi");
        assert!(run(dav().get("x"), &[answer(404, "")]).1.unwrap().is_none());
        let error = run(dav().get("x"), &[answer(401, "")]).1.unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::PermissionDenied);
        assert!(run(dav().get("x"), &[answer(500, "")]).1.is_err());
    }

    #[test]
    fn deleting_a_missing_blob_is_fine() {
        let (sent, result) = run(dav().delete("x"), &[answer(404, "")]);
        assert_eq!(sent, ["DELETE https://host/dav/penta/Drawings/x"]);
        assert!(result.is_ok());
        assert!(run(dav().delete("x"), &[answer(204, "")]).1.is_ok());
        assert!(run(dav().delete("x"), &[answer(500, "")]).1.is_err());
    }

    #[test]
    fn putting_uploads_to_incoming_then_moves() {
        let mut put = dav().put("a", "t1", b"data".to_vec(), true);
        let upload = put.start();
        assert_eq!(
            line(&upload),
            "PUT https://host/dav/penta/Drawings/.incoming/t1"
        );
        assert_eq!(upload.body, b"data");
        let Turn::Send(moved) = put.answer(answer(201, "").into()) else {
            panic!("no move");
        };
        assert_eq!(
            line(&moved),
            "MOVE https://host/dav/penta/Drawings/.incoming/t1"
        );
        assert!(moved.headers.contains(&(
            "Destination",
            "https://host/dav/penta/Drawings/a".to_owned()
        )));
        assert!(moved.headers.contains(&("Overwrite", "T".to_owned())));
        assert!(matches!(
            put.answer(answer(204, "").into()),
            Turn::Done(Ok(()))
        ));
    }

    #[test]
    fn putting_creates_the_incoming_folder_when_it_may_be_missing() {
        let answers = [answer(201, ""), answer(201, ""), answer(201, "")];
        let (sent, result) = run(dav().put("a", "t", Vec::new(), false), &answers);
        let methods: Vec<_> = sent.iter().map(|s| s.split(' ').next().unwrap()).collect();
        assert_eq!(methods, ["MKCOL", "PUT", "MOVE"]);
        assert_eq!(sent[0], "MKCOL https://host/dav/penta/Drawings/.incoming");
        assert!(result.is_ok());
        // It exists already.
        let answers = [answer(405, ""), answer(201, ""), answer(201, "")];
        assert!(
            run(dav().put("a", "t", Vec::new(), false), &answers)
                .1
                .is_ok()
        );
    }

    #[test]
    fn putting_creates_missing_parent_folders_of_a_context_added_after_connecting() {
        // 409: the parent is missing. `penta/Drawings` is; then `penta` too.
        let mkcols = [
            "MKCOL https://host/dav/penta/Drawings/.incoming",
            "MKCOL https://host/dav/penta/Drawings",
            "MKCOL https://host/dav/penta",
        ];
        for missing in 1..=2 {
            // 409s down to the missing folder; then it, each folder above
            // and the PUT and MOVE succeed.
            let mut answers = vec![answer(409, ""); missing];
            answers.extend(vec![answer(201, ""); missing + 3]);
            let (sent, result) = run(dav().put("a", "t", Vec::new(), false), &answers);
            let mut expected = mkcols[..=missing].to_vec();
            expected.extend(mkcols[..missing].iter().rev());
            assert_eq!(sent[..expected.len()], expected, "{missing}");
            assert!(sent[expected.len()].starts_with("PUT "), "{missing}");
            assert!(sent[expected.len() + 1].starts_with("MOVE "), "{missing}");
            assert!(result.is_ok(), "{missing}");
        }
    }

    #[test]
    fn putting_gives_up_when_a_folder_stays_missing() {
        // Even the Server URL is missing.
        let answers = [answer(409, ""), answer(409, ""), answer(409, "")];
        let (sent, result) = run(dav().put("a", "t", Vec::new(), false), &answers);
        assert_eq!(sent.len(), 3);
        assert!(result.is_err());
        // A made parent doesn't help.
        let answers = [answer(409, ""), answer(201, ""), answer(409, "")];
        let (sent, result) = run(dav().put("a", "t", Vec::new(), false), &answers);
        assert_eq!(sent.len(), 3);
        assert!(result.is_err());
    }

    #[test]
    fn a_failed_upload_deletes_the_temporary_blob_and_reports_why() {
        let put = |answers: &[Canned]| run(dav().put("a", "t", Vec::new(), true), answers);
        for (answers, kind, last) in [
            (
                vec![answer(507, ""), answer(204, "")],
                io::ErrorKind::StorageFull,
                1,
            ),
            (
                vec![answer(500, ""), answer(204, "")],
                io::ErrorKind::Other,
                1,
            ),
            (
                vec![answer(201, ""), answer(401, ""), answer(204, "")],
                io::ErrorKind::PermissionDenied,
                2,
            ),
            (
                vec![answer(201, ""), answer(409, ""), answer(204, "")],
                io::ErrorKind::Other,
                2,
            ),
        ] {
            let (sent, result) = put(&answers);
            assert_eq!(
                sent[last],
                "DELETE https://host/dav/penta/Drawings/.incoming/t"
            );
            assert_eq!(result.unwrap_err().kind(), kind);
        }
        let error = put(&[answer(500, ""), answer(500, "")]).1.unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::Other);
    }

    #[test]
    fn a_failed_cleanup_keeps_the_first_error() {
        let mut put = dav().put("a", "t", Vec::new(), true);
        put.start();
        let Turn::Send(_) = put.answer(answer(507, "").into()) else {
            panic!("no cleanup");
        };
        let error = put.failed(io::Error::other("offline"));
        assert_eq!(error.unwrap_err().kind(), io::ErrorKind::StorageFull);
    }

    #[test]
    fn rejected_credentials_and_a_full_server_differ_from_being_offline() {
        let rejected = refuse(401).unwrap_err();
        assert_eq!(rejected.kind(), io::ErrorKind::PermissionDenied);
        let full = refuse(507).unwrap_err();
        assert_eq!(full.kind(), io::ErrorKind::StorageFull);
        for status in [200, 207, 404, 409, 500, 503] {
            assert!(refuse(status).is_ok(), "{status}");
        }
    }

    #[test]
    fn basic_auth_is_base64_of_user_and_password() {
        // RFC 7617's example, and each padding length.
        assert_eq!(
            basic_auth("Aladdin", "open sesame"),
            "Basic QWxhZGRpbjpvcGVuIHNlc2FtZQ=="
        );
        assert_eq!(basic_auth("a", "b"), "Basic YTpi");
        assert_eq!(basic_auth("ab", "c"), "Basic YWI6Yw==");
        assert_eq!(basic_auth("a", ""), "Basic YTo=");
    }

    #[test]
    fn listing_gives_files_but_no_directories_hidden_files_or_the_listed_directory() {
        let xml = r#"<?xml version="1.0" encoding="utf-8"?>
            <D:multistatus xmlns:D="DAV:">
              <D:response><D:href>/dav/penta/</D:href>
                <D:propstat><D:prop><D:resourcetype><D:collection/></D:resourcetype></D:prop></D:propstat>
              </D:response>
              <D:response><D:href>/dav/penta/a%20b&amp;c.excalidraw</D:href>
                <D:propstat><D:prop><D:resourcetype/><D:getcontentlength>12</D:getcontentlength><D:getetag>"e1"</D:getetag></D:prop></D:propstat>
              </D:response>
              <response xmlns="DAV:"><href>https://host/dav/penta/sub/</href>
                <propstat><prop><resourcetype><collection></collection></resourcetype></prop></propstat>
              </response>
              <D:response><D:href>/dav/penta/.incoming-1</D:href>
                <D:propstat><D:prop><D:getcontentlength>3</D:getcontentlength></D:prop></D:propstat>
              </D:response>
              <D:response><D:href>/dav/penta/x</D:href>
                <D:propstat><D:prop><D:getcontentlength>7</D:getcontentlength><D:getlastmodified>Mon, 01 Jan 2024 10:00:00 GMT</D:getlastmodified></D:prop></D:propstat>
                <D:propstat><D:prop><D:foo/></D:prop><D:status>HTTP/1.1 404 Not Found</D:status></D:propstat>
              </D:response>
            </D:multistatus>"#;

        let blobs = parse_listing(xml).unwrap();

        // The ETag is the marker; without one, modified time and size are.
        let expected = [
            ("a b&c.excalidraw", "\"e1\""),
            ("x", "Mon, 01 Jan 2024 10:00:00 GMT-7"),
        ];
        let listed: Vec<_> = blobs
            .iter()
            .map(|b| (b.name.as_str(), b.marker.as_str()))
            .collect();
        assert_eq!(listed, expected);
    }

    /// Name and marker of every blob in `xml`.
    fn listed(xml: &str) -> Vec<(String, String)> {
        parse_listing(xml)
            .unwrap()
            .into_iter()
            .map(|b| (b.name, b.marker))
            .collect()
    }

    #[test]
    fn listings_of_common_servers_give_the_same_blobs() {
        let expected = vec![
            ("a b.epub".to_owned(), "\"e1\"".to_owned()),
            (
                "c.md".to_owned(),
                "Mon, 01 Jan 2024 10:00:00 GMT-7".to_owned(),
            ),
        ];
        let listings = [
            // rclone: `D:` prefix.
            r#"<?xml version="1.0" encoding="UTF-8"?><D:multistatus xmlns:D="DAV:">
            <D:response><D:href>/dav/</D:href><D:propstat><D:prop><D:resourcetype><D:collection xmlns:D="DAV:"/></D:resourcetype></D:prop><D:status>HTTP/1.1 200 OK</D:status></D:propstat></D:response>
            <D:response><D:href>/dav/a%20b.epub</D:href><D:propstat><D:prop><D:getetag>"e1"</D:getetag><D:resourcetype></D:resourcetype></D:prop><D:status>HTTP/1.1 200 OK</D:status></D:propstat></D:response>
            <D:response><D:href>/dav/c.md</D:href><D:propstat><D:prop><D:getlastmodified>Mon, 01 Jan 2024 10:00:00 GMT</D:getlastmodified><D:getcontentlength>7</D:getcontentlength></D:prop><D:status>HTTP/1.1 200 OK</D:status></D:propstat></D:response>
            </D:multistatus>"#,
            // Nextcloud: `d:` prefix, more namespaces, ETag with entities.
            r#"<?xml version="1.0"?>
            <d:multistatus xmlns:d="DAV:" xmlns:s="http://sabredav.org/ns" xmlns:oc="http://owncloud.org/ns" xmlns:nc="http://nextcloud.org/ns">
            <d:response><d:href>/remote.php/dav/files/u/a%20b.epub</d:href><d:propstat><d:prop><d:getetag>&quot;e1&quot;</d:getetag><oc:size>9</oc:size></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response>
            <d:response><d:href>/remote.php/dav/files/u/c.md</d:href><d:propstat><d:prop><d:getlastmodified>Mon, 01 Jan 2024 10:00:00 GMT</d:getlastmodified><d:getcontentlength>7</d:getcontentlength><d:resourcetype/></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat><d:propstat><d:prop><d:getetag/></d:prop><d:status>HTTP/1.1 404 Not Found</d:status></d:propstat></d:response>
            </d:multistatus>"#,
            // Apache mod_dav: `lp1:` prefixes declared per response.
            r#"<?xml version="1.0" encoding="utf-8"?>
            <D:multistatus xmlns:D="DAV:" xmlns:ns0="DAV:">
            <D:response xmlns:lp1="DAV:" xmlns:lp2="http://apache.org/dav/props/"><D:href>/dav/a%20b.epub</D:href><D:propstat><D:prop><lp1:resourcetype/><lp1:getetag>"e1"</lp1:getetag></D:prop><D:status>HTTP/1.1 200 OK</D:status></D:propstat></D:response>
            <D:response xmlns:lp1="DAV:"><D:href>/dav/c.md</D:href><D:propstat><D:prop><lp1:getcontentlength>7</lp1:getcontentlength><lp1:getlastmodified>Mon, 01 Jan 2024 10:00:00 GMT</lp1:getlastmodified></D:prop><D:status>HTTP/1.1 200 OK</D:status></D:propstat></D:response>
            </D:multistatus>"#,
            // nginx dav-ext: no prefix, CDATA for the ETag.
            r#"<?xml version="1.0" encoding="utf-8" ?>
            <multistatus xmlns="DAV:">
            <response><href>/dav/a%20b.epub</href><propstat><prop><getetag><![CDATA["e1"]]></getetag><resourcetype/></prop><status>HTTP/1.1 200 OK</status></propstat></response>
            <response><href>/dav/c.md</href><propstat><prop><getcontentlength>7</getcontentlength><getlastmodified>Mon, 01 Jan 2024 10:00:00 GMT</getlastmodified></prop><status>HTTP/1.1 200 OK</status></propstat></response>
            </multistatus>"#,
        ];
        for xml in listings {
            assert_eq!(listed(xml), expected);
        }
    }

    #[test]
    fn character_references_and_unknown_entities_in_a_name_are_read() {
        let xml = "<multistatus><response><href>/d/a&#38;&#x42;&lt;&unknown;.md</href></response></multistatus>";
        assert_eq!(listed(xml)[0].0, "a&B<.md");
    }

    #[test]
    fn malformed_answers_fail_naming_the_place() {
        for xml in [
            "<multistatus><response><href>/a</response></multistatus>",
            "<multistatus><response><href>/a</href></response>",
            "<multistatus><response><href>/a&b</href></response></multistatus>",
            "<html><body>Login</body></htm",
        ] {
            let error = parse_listing(xml).unwrap_err().to_string();
            assert!(error.starts_with("line 1, column "), "{error}");
        }
    }
}
