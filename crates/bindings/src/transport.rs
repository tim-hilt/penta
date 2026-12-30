//! The client's HTTP sender (ADR-0012, ADR-0048): `URLSession` on Apple
//! platforms implements `HttpTransport`, and `TransportSender` plugs it into
//! `penta-cloud`'s `HttpSender`. The client keeps the promises of that
//! interface (timeouts, redirects, no cookies or cache, https certificates
//! judged by the system); this only translates.
//!
//! The client spools an answer's body to a file and returns its path. The file
//! is opened and unlinked at once, so it is gone however the body ends: read to
//! the end, abandoned, or never read.

use std::fs::{self, File};
use std::io::{self, Read};
use std::path::Path;
use std::sync::Arc;

use penta_cloud::HttpSender;
use penta_cloud::webdav_protocol::{Body, HttpAnswer, HttpRequest};

/// A request header.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct HttpHeader {
    pub name: String,
    pub value: String,
}

/// What to send; the client must refuse any URL that is not https.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct TransportRequest {
    pub method: String,
    pub url: String,
    pub headers: Vec<HttpHeader>,
    pub body: Vec<u8>,
    /// Whether a redirect is followed. If not, the 3xx answer is returned.
    pub follow_redirects: bool,
}

/// Any answer, whatever its status.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct TransportAnswer {
    pub status: u16,
    pub headers: Vec<HttpHeader>,
    /// A file with the body, which the core opens and removes at once.
    pub body_file: String,
}

/// Why no answer arrived.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Error)]
pub enum TransportError {
    /// The Device has no network.
    Offline,
    /// Connecting took over 10 s, or the answer over 30 s to begin.
    TimedOut,
    /// A redirect the client refused: to a URL that is not https.
    Refused { reason: String },
    /// Anything else: an unknown host, an untrusted certificate, a lost
    /// connection.
    Failed { reason: String },
}

impl std::fmt::Display for TransportError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

impl From<uniffi::UnexpectedUniFFICallbackError> for TransportError {
    fn from(error: uniffi::UnexpectedUniFFICallbackError) -> Self {
        Self::Failed {
            reason: error.reason,
        }
    }
}

/// Sends one request over the network, blocking its caller's thread.
#[uniffi::export(with_foreign)]
pub trait HttpTransport: Send + Sync {
    /// Called from the threads of Connect and Sync, never the main thread, and
    /// possibly from several at once.
    fn send(&self, request: TransportRequest) -> Result<TransportAnswer, TransportError>;
}

/// An `HttpSender` that sends through the client's transport.
pub(crate) struct TransportSender(pub Arc<dyn HttpTransport>);

impl HttpSender for TransportSender {
    fn send(&self, request: &HttpRequest) -> io::Result<HttpAnswer> {
        let answer = self
            .0
            .send(TransportRequest {
                method: request.method.to_owned(),
                url: request.url.clone(),
                headers: request
                    .headers
                    .iter()
                    .map(|(name, value)| HttpHeader {
                        name: (*name).to_owned(),
                        value: value.clone(),
                    })
                    .collect(),
                body: request.body.clone(),
                follow_redirects: request.follow_redirects,
            })
            .map_err(io::Error::from)?;
        let body = open_spooled(Path::new(&answer.body_file))?;
        Ok(HttpAnswer {
            status: answer.status,
            headers: answer
                .headers
                .into_iter()
                .map(|h| (h.name, h.value))
                .collect(),
            body: Body::new(body),
        })
    }
}

impl From<TransportError> for io::Error {
    fn from(error: TransportError) -> Self {
        match error {
            TransportError::Offline => io::ErrorKind::NotConnected.into(),
            TransportError::TimedOut => io::ErrorKind::TimedOut.into(),
            TransportError::Refused { reason } => {
                io::Error::new(io::ErrorKind::InvalidInput, reason)
            }
            TransportError::Failed { reason } => io::Error::other(reason),
        }
    }
}

/// Opens the spooled body at `path` and removes the file, also if opening
/// fails.
fn open_spooled(path: &Path) -> io::Result<impl Read + Send + use<>> {
    let file = File::open(path);
    let _ = fs::remove_file(path);
    file
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    /// Answers 200 with a body in a fresh file; remembers the request.
    struct Canned {
        dir: std::path::PathBuf,
        seen: Mutex<Option<TransportRequest>>,
        result: Mutex<Option<TransportError>>,
    }

    impl Canned {
        fn new(name: &str) -> Arc<Self> {
            let dir = std::env::temp_dir().join(format!("penta-transport-{name}"));
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(&dir).unwrap();
            Arc::new(Self {
                dir,
                seen: Mutex::default(),
                result: Mutex::default(),
            })
        }

        fn files_left(&self) -> usize {
            fs::read_dir(&self.dir).unwrap().count()
        }
    }

    impl HttpTransport for Canned {
        fn send(&self, request: TransportRequest) -> Result<TransportAnswer, TransportError> {
            *self.seen.lock().unwrap() = Some(request);
            if let Some(error) = self.result.lock().unwrap().take() {
                return Err(error);
            }
            let body_file = self.dir.join("body");
            fs::write(&body_file, "hello").unwrap();
            Ok(TransportAnswer {
                status: 207,
                headers: vec![HttpHeader {
                    name: "ETag".into(),
                    value: "\"x\"".into(),
                }],
                body_file: body_file.to_string_lossy().into_owned(),
            })
        }
    }

    fn request() -> HttpRequest {
        HttpRequest {
            method: "PROPFIND",
            url: "https://dav.example/x".into(),
            headers: vec![("Depth", "1".into())],
            body: b"<x/>".to_vec(),
            follow_redirects: true,
        }
    }

    #[test]
    fn a_request_goes_out_and_the_answer_comes_back_whole() {
        let transport = Canned::new("whole");
        let answer = TransportSender(transport.clone()).send(&request()).unwrap();

        assert_eq!(answer.status, 207);
        assert_eq!(answer.header("etag"), Some("\"x\""));
        assert_eq!(answer.body.into_text().unwrap(), "hello");
        let seen = transport.seen.lock().unwrap().take().unwrap();
        assert_eq!(seen.method, "PROPFIND");
        assert_eq!(seen.url, "https://dav.example/x");
        assert_eq!(seen.headers[0].name, "Depth");
        assert_eq!(seen.body, b"<x/>");
        assert!(seen.follow_redirects);
    }

    #[test]
    fn the_spooled_file_is_gone_before_the_body_is_read() {
        let transport = Canned::new("gone");
        let answer = TransportSender(transport.clone()).send(&request()).unwrap();
        assert_eq!(transport.files_left(), 0);
        drop(answer);
        assert_eq!(transport.files_left(), 0);
    }

    #[test]
    fn a_missing_spool_file_is_an_error() {
        struct Nothing;
        impl HttpTransport for Nothing {
            fn send(&self, _: TransportRequest) -> Result<TransportAnswer, TransportError> {
                Ok(TransportAnswer {
                    status: 200,
                    headers: Vec::new(),
                    body_file: "/nonexistent/penta".into(),
                })
            }
        }
        let error = TransportSender(Arc::new(Nothing))
            .send(&request())
            .unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::NotFound);
    }

    #[test]
    fn failures_keep_their_kind() {
        let kind = |error: TransportError| {
            let transport = Canned::new("kind");
            *transport.result.lock().unwrap() = Some(error);
            TransportSender(transport)
                .send(&request())
                .unwrap_err()
                .kind()
        };
        assert_eq!(kind(TransportError::Offline), io::ErrorKind::NotConnected);
        assert_eq!(kind(TransportError::TimedOut), io::ErrorKind::TimedOut);
        assert_eq!(
            kind(TransportError::Refused { reason: "x".into() }),
            io::ErrorKind::InvalidInput
        );
        assert_eq!(
            kind(TransportError::Failed { reason: "x".into() }),
            io::ErrorKind::Other
        );
    }
}
