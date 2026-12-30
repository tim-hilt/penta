//! The native WebDAV storage: the Cloud Provider for self-hosting (ADR-0012).
//! Any WebDAV server works, e.g. `rclone serve webdav`.
//!
//! The protocol (`webdav_protocol`) says what to send and what the answers
//! mean; this sends it through an `HttpSender`: HTTPS only, blocking (no async
//! runtime).

use crate::http::{Http, HttpSender};
use crate::storage::{Blob, ConnectError, Storage, check_name};
use crate::webdav_protocol::{Exchange, Turn, WebDav};
use penta_base::files::unique_name;
use std::fmt;
use std::io::{self, Read};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::time::{SystemTime, UNIX_EPOCH};

/// The folder of a Context in the `penta` folder of a WebDAV server
/// (`penta/Drawings`). A rejected login (HTTP 401) is an
/// `io::ErrorKind::PermissionDenied` error, a full server (507) is
/// `StorageFull`, anything else that fails to connect is another kind.
pub struct WebDavStorage {
    http: Http,
    protocol: WebDav,
    /// Whether the `.incoming` folder is known to exist.
    incoming_exists: AtomicBool,
}

impl fmt::Debug for WebDavStorage {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.debug_struct("WebDavStorage")
            .field("protocol", &self.protocol)
            .finish_non_exhaustive()
    }
}

impl WebDavStorage {
    /// Connects to the WebDAV server at `url` and checks the details. Creates
    /// the `penta` folder inside `url` if it's missing; uses it if not. The
    /// folder of `context` ("Drawings") in it is made by the first `put`. Sends
    /// with `sender`.
    pub fn connect(
        url: &str,
        username: &str,
        password: &str,
        context: &str,
        sender: Arc<dyn HttpSender>,
    ) -> Result<Self, ConnectError> {
        let storage = Self::resume(url, username, password, context, sender)?;
        storage.run(storage.protocol.connect())?;
        Ok(storage)
    }

    /// The storage of a server that was connected before, e.g. at the last
    /// launch. Contacts nobody, so it works offline; errors show on use. The
    /// `url` must be https.
    pub fn resume(
        url: &str,
        username: &str,
        password: &str,
        context: &str,
        sender: Arc<dyn HttpSender>,
    ) -> Result<Self, ConnectError> {
        Ok(Self {
            http: Http::new(sender),
            protocol: WebDav::new(url, username, password, context)?,
            incoming_exists: AtomicBool::new(false),
        })
    }

    /// Runs `exchange` to its result, sending each request it asks for.
    fn run<E: Exchange>(&self, mut exchange: E) -> E::Output {
        let mut request = exchange.start();
        loop {
            let answer = match self.http.send(&request) {
                Ok(answer) => answer,
                Err(error) => return exchange.failed(error),
            };
            match exchange.answer(answer) {
                Turn::Send(next) => request = next,
                Turn::Done(output) => return output,
            }
        }
    }
}

impl Storage for WebDavStorage {
    fn put(&self, name: &str, data: &mut dyn Read) -> io::Result<()> {
        check_name(name)?;
        let mut bytes = Vec::new();
        data.read_to_end(&mut bytes)?;
        // The temporary names of all Devices share one folder.
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |t| t.as_nanos());
        let temp = format!("{nanos}-{}", unique_name());
        let known = self.incoming_exists.load(Relaxed);
        let result = self.run(self.protocol.put(name, &temp, bytes, known));
        // Maybe the folder was removed from outside.
        self.incoming_exists.store(result.is_ok(), Relaxed);
        result
    }

    fn get(&self, name: &str) -> io::Result<Option<Box<dyn Read + Send>>> {
        check_name(name)?;
        let body = self.run(self.protocol.get(name))?;
        Ok(body.map(|body| Box::new(body) as Box<dyn Read + Send>))
    }

    fn list(&self) -> io::Result<Option<Vec<Blob>>> {
        let blobs = self.run(self.protocol.list())?;
        if blobs.is_none() {
            self.incoming_exists.store(false, Relaxed);
        }
        Ok(blobs)
    }

    fn delete(&self, name: &str) -> io::Result<()> {
        check_name(name)?;
        self.run(self.protocol.delete(name))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::contract::{Scratch, storage_contract_tests};
    use crate::webdav_protocol::WebDav;
    use crate::webdav_protocol::{FOLDER, basic_auth};
    use std::fs;
    use std::io::{BufRead, BufReader};
    use std::net::TcpListener;
    use std::process::{Child, Command, Stdio};
    use std::sync::mpsc;
    use std::thread;
    use std::time::{Duration, Instant};

    use crate::test_sender::TcpSender;

    fn sender() -> Arc<dyn HttpSender> {
        Arc::new(TcpSender::new())
    }

    /// Like `WebDavStorage::resume` for a plain http URL, which only tests
    /// may use: the servers on localhost have no certificate.
    fn resume_plain(url: &str, user: &str, pass: &str, context: &str) -> WebDavStorage {
        WebDavStorage {
            http: Http::new(sender()).allowing_http(),
            protocol: WebDav::new_allowing_http(url, user, pass, context),
            incoming_exists: AtomicBool::new(false),
        }
    }

    fn connect_plain(
        url: &str,
        user: &str,
        pass: &str,
        context: &str,
    ) -> Result<WebDavStorage, ConnectError> {
        let storage = resume_plain(url, user, pass, context);
        storage.run(storage.protocol.connect())?;
        Ok(storage)
    }

    const USER: &str = "reader";
    const PASSWORD: &str = "s3cret";

    /// An `rclone serve` process on localhost, serving a directory over plain
    /// http. None when rclone isn't installed, so tests skip.
    struct Rclone {
        child: Child,
        url: String,
        dir: Scratch,
    }

    impl Rclone {
        fn start(protocol: &str) -> Option<Self> {
            let installed = Command::new("rclone")
                .arg("version")
                .stdout(Stdio::null())
                .status()
                .is_ok_and(|status| status.success());
            if !installed {
                eprintln!("skipped: rclone is not installed");
                return None;
            }
            let dir = Scratch::new("webdav-served");
            let mut child = Command::new("rclone")
                .args(["serve", protocol])
                .arg(&dir.0)
                .args(["--addr", "127.0.0.1:0"])
                .args(["--user", USER, "--pass", PASSWORD])
                .stdout(Stdio::null())
                .stderr(Stdio::piped())
                .spawn()
                .unwrap();
            let url = match announced_url(child.stderr.take().unwrap()) {
                Ok(url) => url,
                Err(printed) => {
                    let _ = child.kill();
                    let _ = child.wait();
                    panic!("rclone did not start; it printed:\n{printed}");
                }
            };
            Some(Self { child, url, dir })
        }

        fn webdav() -> Option<Self> {
            Self::start("webdav")
        }

        fn connect(&self) -> Result<WebDavStorage, ConnectError> {
            self.connect_as(USER, PASSWORD)
        }

        fn connect_as(&self, user: &str, pass: &str) -> Result<WebDavStorage, ConnectError> {
            connect_plain(&self.url, user, pass, "Drawings")
        }

        fn stop(&mut self) {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }

    impl Drop for Rclone {
        fn drop(&mut self) {
            self.stop();
        }
    }

    /// The URL `rclone` serves on, read from its start message
    /// ("... started on [http://127.0.0.1:PORT/]") on `log`, so the OS picks
    /// the port and nobody can take it first. Err holds what it printed
    /// when it said nothing like that within `START_TIMEOUT`. A thread keeps
    /// draining `log` afterwards so `rclone` never blocks on a full pipe.
    fn announced_url(log: impl Read + Send + 'static) -> Result<String, String> {
        const START_TIMEOUT: Duration = Duration::from_secs(10);
        let (lines, received) = mpsc::channel();
        thread::spawn(move || {
            for line in BufReader::new(log).lines().map_while(Result::ok) {
                let _ = lines.send(line);
            }
        });
        let deadline = Instant::now() + START_TIMEOUT;
        let mut printed = String::new();
        while let Ok(line) =
            received.recv_timeout(deadline.saturating_duration_since(Instant::now()))
        {
            if let Some((_, rest)) = line.split_once("started on [")
                && let Some((url, _)) = rest.split_once(']')
            {
                return Ok(url.trim_end_matches('/').to_string());
            }
            printed += &line;
            printed.push('\n');
        }
        Err(printed)
    }

    fn webdav_storage() -> Option<(Rclone, WebDavStorage)> {
        let server = Rclone::webdav()?;
        let storage = server.connect().unwrap();
        Some((server, storage))
    }

    mod webdav_storage {
        use super::*;
        storage_contract_tests!(webdav_storage);
    }

    #[test]
    fn connecting_needs_an_https_url() {
        for url in [
            "http://example.com",
            "example.com",
            "ftp://x",
            "",
            "https:/x",
        ] {
            let error = WebDavStorage::connect(url, "u", "p", "Drawings", sender()).unwrap_err();
            assert_eq!(error, ConnectError::NotHttps, "{url:?}");
        }
    }

    #[test]
    fn resuming_needs_an_https_url_but_contacts_no_server() {
        assert_eq!(
            WebDavStorage::resume("http://example.com", "u", "p", "Drawings", sender())
                .unwrap_err(),
            ConnectError::NotHttps
        );
        assert!(
            WebDavStorage::resume("https://example.com", "u", "p", "Drawings", sender()).is_ok()
        );
        // Nobody listens there: resuming works offline, using it fails.
        assert!(
            resume_plain("http://127.0.0.1:1", "u", "p", "Drawings")
                .list()
                .is_err()
        );
    }

    #[test]
    fn connecting_to_nothing_is_unreachable() {
        let port = TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .port();
        let url = format!("http://127.0.0.1:{port}");
        let error = connect_plain(&url, "u", "p", "Drawings").unwrap_err();
        assert_eq!(error, ConnectError::Unreachable);
    }

    #[test]
    fn connecting_with_a_wrong_password_or_user_is_wrong_credentials() {
        let Some(server) = Rclone::webdav() else {
            return;
        };
        for (user, pass) in [(USER, "nope"), ("nobody", PASSWORD), ("", "")] {
            let error = server.connect_as(user, pass).unwrap_err();
            assert_eq!(error, ConnectError::WrongCredentials, "{user:?}");
        }
    }

    #[test]
    fn connecting_to_a_server_that_is_no_webdav_server_is_not_webdav() {
        let Some(server) = Rclone::start("http") else {
            return;
        };
        assert_eq!(server.connect().unwrap_err(), ConnectError::NotWebDav);
    }

    #[test]
    fn connecting_creates_the_penta_folder_and_reuses_what_is_in_it() {
        let Some(server) = Rclone::webdav() else {
            return;
        };
        let penta = server.dir.0.join(FOLDER);
        let folder = penta.join("Drawings");
        assert!(!penta.exists());

        let first = server.connect().unwrap();
        assert!(penta.is_dir() && !folder.exists());
        first.put("blob", &mut &b"kept"[..]).unwrap();

        let second = server.connect().unwrap();
        assert_eq!(
            crate::storage::get_bytes(&second, "blob").unwrap().unwrap(),
            b"kept"
        );
        assert_eq!(fs::read(folder.join("blob")).unwrap(), b"kept");
    }

    #[test]
    fn a_context_added_after_connecting_gets_its_folder_on_the_first_put() {
        let Some(server) = Rclone::webdav() else {
            return;
        };
        server.connect().unwrap();
        // An update brings Tasks; the connection is resumed, not made again.
        let tasks = resume_plain(&server.url, USER, PASSWORD, "Tasks");
        tasks.put("task.md", &mut &b"kept"[..]).unwrap();
        let folder = server.dir.0.join(FOLDER).join("Tasks");
        assert_eq!(fs::read(folder.join("task.md")).unwrap(), b"kept");
    }

    #[test]
    fn a_url_with_a_path_keeps_everything_inside_it() {
        let Some(server) = Rclone::webdav() else {
            return;
        };
        fs::create_dir(server.dir.0.join("my files")).unwrap();

        let url = format!("{}/my%20files/", server.url);
        let storage = connect_plain(&url, USER, PASSWORD, "Drawings").unwrap();
        storage.put("blob", &mut &b"x"[..]).unwrap();

        assert!(server.dir.0.join("my files/penta/Drawings/blob").is_file());
    }

    #[test]
    fn rejected_credentials_during_use_differ_from_being_offline() {
        let Some((mut server, mut storage)) = webdav_storage() else {
            return;
        };
        storage.put("blob", &mut &b"x"[..]).unwrap();

        // The password changed on the server.
        storage.protocol.auth = basic_auth(USER, "changed");
        for error in [
            storage.list().unwrap_err(),
            storage.get("blob").map(|_| ()).unwrap_err(),
            storage.put("other", &mut &b"y"[..]).unwrap_err(),
            storage.delete("blob").unwrap_err(),
        ] {
            assert_eq!(error.kind(), io::ErrorKind::PermissionDenied);
        }

        // The server went away.
        storage.protocol.auth = basic_auth(USER, PASSWORD);
        server.stop();
        let error = storage.list().unwrap_err();
        assert_ne!(error.kind(), io::ErrorKind::PermissionDenied);
    }
}
