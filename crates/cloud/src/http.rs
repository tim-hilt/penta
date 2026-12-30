//! The one interface the Cloud Providers send HTTP through (ADR-0012,
//! ADR-0016): WebDAV, Google Drive, OneDrive and the OAuth sign-ins build an
//! `HttpRequest`, and an `HttpSender` turns it into an `HttpAnswer`. The
//! sender is passed in where a storage or sign-in is made. `UreqSender` is the
//! only implementation; it is the only place that knows `ureq`.
//!
//! Every sender must keep these promises:
//!
//! - **Any status is an answer**, never an error. An `Err` means no answer
//!   arrived at all (no network, an unknown host, an untrusted certificate, a
//!   timeout), which the providers report as unreachable; its kind is kept as
//!   it is, so the providers can tell it from a rejected login.
//! - **Timeouts**: 10 s to connect and 30 s for the answer to begin. A whole
//!   transfer has no limit, as long as it makes progress.
//! - **Redirects** are followed only if `HttpRequest::follow_redirects` says
//!   so (WebDAV). Otherwise the 3xx answer is returned as it is: Graph's
//!   download URLs are authorized already and refuse the token that was sent
//!   to the API, so its caller follows them itself.
//! - **`Authorization`** is dropped when a redirect leads to another host, and
//!   a redirect to a URL that is not https is refused.
//! - **The body is streamed**: `HttpAnswer::body` reads from the network as the
//!   caller reads, and dropping it unread abandons the transfer.
//! - **Safe to share**: requests may come from several threads at once, and
//!   nothing is kept between them (no cookies, no cache).
//!
//! https is not up to the sender: `Http` refuses any other URL before the
//! sender sees it.

use crate::webdav_protocol::{Body, HttpAnswer, HttpRequest, is_https};
use std::io;
use std::sync::Arc;
use std::time::Duration;

/// Sends one request over the network; see the module for what it must keep.
pub trait HttpSender: Send + Sync {
    fn send(&self, request: &HttpRequest) -> io::Result<HttpAnswer>;
}

/// A sender that sends to https URLs only, whichever it wraps. Only tests can
/// lift that, for the fake servers on localhost.
#[derive(Clone)]
pub(crate) struct Http {
    sender: Arc<dyn HttpSender>,
    https_only: bool,
}

impl Http {
    pub fn new(sender: Arc<dyn HttpSender>) -> Self {
        Self {
            sender,
            https_only: true,
        }
    }

    #[cfg(test)]
    pub fn allowing_http(mut self) -> Self {
        self.https_only = false;
        self
    }

    /// Sends `request`; a URL that is not https is `InvalidInput`.
    pub fn send(&self, request: &HttpRequest) -> io::Result<HttpAnswer> {
        if self.https_only && !is_https(&request.url) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("{} is not an https URL", request.url),
            ));
        }
        self.sender.send(request)
    }
}

/// Sends with `ureq`, on the platform's TLS: the Security framework and the
/// Device's trust store on Apple platforms, rustls with the bundled public
/// roots elsewhere.
pub struct UreqSender {
    following: ureq::Agent,
    not_following: ureq::Agent,
}

impl UreqSender {
    pub fn new() -> Self {
        Self::with_tls(tls_config(), true)
    }

    /// For the fake servers on localhost, which speak plain http.
    #[cfg(test)]
    pub(crate) fn allowing_http() -> Self {
        Self::with_tls(tls_config(), false)
    }

    /// Trusts only the certificate `der`, for tests with a self-signed server.
    #[cfg(test)]
    pub(crate) fn trusting(der: &[u8]) -> Self {
        let roots = ureq::tls::RootCerts::new_with_certs(&[
            ureq::tls::Certificate::from_der(der).to_owned()
        ]);
        let tls = ureq::tls::TlsConfig::builder()
            .provider(tls_config().provider())
            .root_certs(roots)
            .build();
        Self::with_tls(tls, true)
    }

    fn with_tls(tls: ureq::tls::TlsConfig, https_only: bool) -> Self {
        let agent = |redirects: u32| {
            let config = ureq::Agent::config_builder()
                // Redirects to http are refused whatever the first URL was.
                .https_only(https_only)
                // PROPFIND, MKCOL and MOVE.
                .allow_non_standard_methods(true)
                .http_status_as_error(false)
                .max_redirects(redirects)
                .max_redirects_will_error(false)
                .tls_config(tls.clone())
                .timeout_connect(Some(Duration::from_secs(10)))
                .timeout_recv_response(Some(Duration::from_secs(30)))
                .build();
            ureq::Agent::new_with_config(config)
        };
        Self {
            following: agent(10),
            not_following: agent(0),
        }
    }
}

impl Default for UreqSender {
    fn default() -> Self {
        Self::new()
    }
}

impl HttpSender for UreqSender {
    fn send(&self, request: &HttpRequest) -> io::Result<HttpAnswer> {
        let mut builder = ureq::http::Request::builder()
            .method(request.method)
            .uri(&request.url);
        for (name, value) in &request.headers {
            builder = builder.header(*name, value);
        }
        let mut body = request.body.as_slice();
        let built = builder
            .body(ureq::SendBody::from_reader(&mut body))
            .map_err(io::Error::other)?;
        let agent = if request.follow_redirects {
            &self.following
        } else {
            &self.not_following
        };
        let response = agent.run(built).map_err(ureq::Error::into_io)?;
        let headers = response
            .headers()
            .iter()
            .filter_map(|(name, value)| Some((name.to_string(), value.to_str().ok()?.to_owned())))
            .collect();
        Ok(HttpAnswer {
            status: response.status().as_u16(),
            headers,
            body: Body::new(response.into_body().into_reader()),
        })
    }
}

fn tls_config() -> ureq::tls::TlsConfig {
    #[cfg(target_vendor = "apple")]
    return ureq::tls::TlsConfig::builder()
        .provider(ureq::tls::TlsProvider::NativeTls)
        .root_certs(ureq::tls::RootCerts::PlatformVerifier)
        .build();
    #[cfg(not(target_vendor = "apple"))]
    ureq::tls::TlsConfig::default()
}

/// An `Http` for the fake servers on localhost, which speak plain http.
#[cfg(test)]
pub(crate) fn test_http() -> Http {
    Http::new(Arc::new(UreqSender::allowing_http())).allowing_http()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    /// Remembers the URLs it was asked for.
    struct Recording(Mutex<Vec<String>>);

    impl HttpSender for Recording {
        fn send(&self, request: &HttpRequest) -> io::Result<HttpAnswer> {
            self.0.lock().unwrap().push(request.url.clone());
            Ok(HttpAnswer::new(204, Vec::new()))
        }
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

    #[test]
    fn only_https_urls_reach_the_sender() {
        let sender = Arc::new(Recording(Mutex::default()));
        let http = Http::new(sender.clone());
        assert!(http.send(&get("https://host/a")).is_ok());
        assert!(http.send(&get("HTTPS://host/b")).is_ok());
        for url in ["http://host/c", "ftp://host", "host", ""] {
            let error = http.send(&get(url)).unwrap_err();
            assert_eq!(error.kind(), io::ErrorKind::InvalidInput, "{url:?}");
        }
        assert_eq!(
            *sender.0.lock().unwrap(),
            ["https://host/a", "HTTPS://host/b"]
        );
    }

    #[test]
    fn tests_can_allow_plain_http() {
        let sender = Arc::new(Recording(Mutex::default()));
        let http = Http::new(sender.clone()).allowing_http();
        assert!(http.send(&get("http://127.0.0.1/x")).is_ok());
    }

    #[test]
    fn answers_find_headers_in_any_case() {
        let mut answer = HttpAnswer::new(307, Vec::new());
        answer
            .headers
            .push(("location".into(), "https://x/y".into()));
        assert_eq!(answer.header("Location"), Some("https://x/y"));
        assert_eq!(answer.header("etag"), None);
    }
}
