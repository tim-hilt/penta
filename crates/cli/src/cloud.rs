//! `penta cloud connect|disconnect|status` and `penta sync` (ADR-0012): Cloud
//! Backing with a WebDAV server, and one Sync of every Context folder per run.

use std::fs;
use std::io::{self, BufRead, Read};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use penta_base::clock::{iso8601, now_ms};
use penta_base::json::{self, Value};
use penta_cloud::folders::{self, FOLDERS};
use penta_cloud::{Busy, ConnectError, ContextFolder, Storage, SyncState, sync_once};

use crate::{Account, Args, Failure, Host};

const HELP: &str = "\
Usage: penta cloud connect --provider webdav --url <https-url> --user <user> [options]
       penta cloud disconnect [options]
       penta cloud status [options]

connect checks the server, keeps the account in a file only you can read and
Syncs at once, merging the Tasks of this Device with the server's. The password
is asked for with echo off, or read from standard input by --password-stdin;
it is never an argument.
disconnect stops Cloud Backing and keeps every Task on this Device.
status shows the Cloud Provider, the server, the last Sync and any error.

Options:
  --provider webdav   connect: the Cloud Provider
  --url <https-url>   connect: the server
  --user <user>       connect: the account name
  --password-stdin    connect: read the password from standard input
  --json              Print the result as JSON
";

pub(crate) const HELP_SYNC: &str = "\
Usage: penta sync [options]

Runs one Sync now and prints how many files it changed on this Device. Fails if
the Device is not Connected, another Sync is running or the Sync went wrong;
nothing is lost then.

Options:
  --json   Print {\"changed\": n}
";

pub(crate) fn help() -> &'static str {
    HELP
}

/// Runs `words` (after `cloud`).
pub(crate) fn run(
    words: &[&str],
    args: &Args,
    stdin: &mut dyn Read,
    host: &dyn Host,
) -> Result<String, Failure> {
    let json = args.has("--json");
    args.only_flags(match words {
        ["connect", ..] => &["--provider", "--url", "--user", "--password-stdin"],
        _ => &[],
    })?;
    match words {
        ["connect"] => connect(args, stdin, host, json),
        ["disconnect"] => disconnect(host),
        ["status"] => status(host, json),
        ["connect" | "disconnect" | "status", ..] => {
            Err(Failure::Usage(format!("{} takes no arguments", words[0])))
        }
        [] => Err(Failure::Usage("cloud needs a command; see --help".into())),
        [other, ..] => Err(Failure::Usage(format!("unknown cloud command {other}"))),
    }
}

fn connect(
    args: &Args,
    stdin: &mut dyn Read,
    host: &dyn Host,
    json: bool,
) -> Result<String, Failure> {
    let required = |flag| {
        args.value(flag)?
            .ok_or_else(|| Failure::Usage(format!("connect needs {flag}")))
    };
    let provider = required("--provider")?;
    if provider != "webdav" {
        return Err(Failure::Usage(format!(
            "unsupported provider {provider}; only webdav"
        )));
    }
    let (url, user) = (required("--url")?, required("--user")?);
    if let Some(account) = host.load_account()? {
        return Err(Failure::Failed(format!(
            "already connected to {}; run `penta cloud disconnect` first",
            account.url
        )));
    }
    let password = if args.has("--password-stdin") {
        let mut input = String::new();
        io::BufReader::new(stdin).read_line(&mut input)?;
        input.trim_end_matches(['\r', '\n']).to_owned()
    } else {
        host.prompt_password("Password: ")?
    };
    let account = Account {
        url: url.to_owned(),
        user: user.to_owned(),
        password,
    };
    let storages = folders::open_storages(|folder| host.connect_webdav(&account, folder))
        .map_err(|e| Failure::Failed(connect_message(&e).into()))?;
    host.save_account(&account)?;
    let changed = sync(host, &storages).map_err(|failure| {
        Failure::Failed(format!(
            "connected, but the first Sync failed: {}",
            failure.message()
        ))
    })?;
    Ok(if json {
        let mut status = status_json(host)?;
        if let Some(o) = status.as_object_mut() {
            o.insert("changed".into(), json::number(changed as u64));
        }
        format!("{}\n", status.to_json())
    } else {
        format!("Connected to {url}\n{}", changes_text(changed))
    })
}

/// The wording of the app's Settings.
fn connect_message(error: &ConnectError) -> &'static str {
    match error {
        ConnectError::WrongCredentials => "Wrong username or password",
        ConnectError::Unreachable => "Server not reachable, or its certificate is not trusted",
        ConnectError::NotHttps => {
            "URL must start with https://, so your password never travels in plain text"
        }
        ConnectError::NotWebDav => "Not a WebDAV server",
        _ => "Not a WebDAV connection",
    }
}

fn disconnect(host: &dyn Host) -> Result<String, Failure> {
    host.clear_account()?;
    SyncState::forget(&host.sync_state_folder())?;
    Ok("Disconnected; every Task stays on this Device\n".into())
}

/// Runs one Sync now, for `penta sync`.
pub(crate) fn sync_command(args: &Args, host: &dyn Host) -> Result<String, Failure> {
    args.only_flags(&[])?;
    let changed = sync_connected(host)?
        .ok_or_else(|| Failure::Failed("not connected; run `penta cloud connect`".into()))?;
    Ok(if args.has("--json") {
        format!(
            "{}\n",
            json::object([("changed", json::number(changed as u64))]).to_json()
        )
    } else {
        changes_text(changed)
    })
}

/// Syncs after a command changed Tasks, so other Devices see the change
/// without `penta sync`. Does nothing if the Device is not Connected. The
/// change is kept whatever happens; a failure only says the Sync did not run.
pub(crate) fn sync_after_change(host: &dyn Host) -> Result<(), Failure> {
    sync_connected(host).map(drop)
}

/// One Sync with the saved account: the number of local files it changed, or
/// none if there is no account.
fn sync_connected(host: &dyn Host) -> Result<Option<usize>, Failure> {
    let Some(account) = host.load_account()? else {
        return Ok(None);
    };
    let storages = folders::open_storages(|folder| host.resume_webdav(&account, folder))
        .map_err(|e| Failure::Failed(connect_message(&e).into()))?;
    sync(host, &storages).map(Some)
}

fn changes_text(changed: usize) -> String {
    match changed {
        0 => "Synced; nothing changed on this Device\n".into(),
        1 => "Synced; 1 file changed on this Device\n".into(),
        n => format!("Synced; {n} files changed on this Device\n"),
    }
}

/// One Sync of every Context folder with `storages` (in `FOLDERS` order),
/// noting its result for `status`. Gives the number of local files it changed.
/// A Sync that found another one running notes nothing: it did not happen.
fn sync(host: &dyn Host, storages: &[Arc<dyn Storage>]) -> Result<usize, Failure> {
    let result = sync_folders(host, storages);
    match &result {
        Ok(_) => record(host, Some(iso8601(now_ms())), None)?,
        Err(Sync::Failed(message)) => record(host, None, Some(message))?,
        Err(Sync::Busy) => {}
    }
    result.map_err(|e| match e {
        Sync::Busy => Failure::Failed("another Sync is running; try again in a moment".into()),
        Sync::Failed(message) => Failure::Failed(message),
    })
}

enum Sync {
    Busy,
    Failed(String),
}

fn sync_folders(host: &dyn Host, storages: &[Arc<dyn Storage>]) -> Result<usize, Sync> {
    let failed = |e: io::Error| Sync::Failed(e.to_string());
    let root = host.tasks_folder();
    let root = root.parent().unwrap_or(&root);
    let state_root = host.sync_state_folder();
    let mut owned = Vec::new();
    for (folder, storage) in FOLDERS.iter().zip(storages) {
        let dir = root.join(folder.local);
        fs::create_dir_all(&dir).map_err(failed)?;
        let state = SyncState::open(state_root.join(folder.state)).map_err(failed)?;
        owned.push((dir, state, storage, (folder.merge)()));
    }
    let contexts: Vec<_> = owned
        .iter()
        .map(|(dir, state, storage, merge)| ContextFolder {
            dir,
            state,
            storage: storage.as_ref(),
            merge: Arc::clone(merge),
        })
        .collect();
    let outcomes =
        sync_once(&contexts, &AtomicBool::new(false), &|_| {}).map_err(|Busy| Sync::Busy)?;
    if let Some(error) = outcomes.iter().find_map(|o| o.error.as_ref()) {
        return Err(Sync::Failed(error.to_string()));
    }
    if outcomes.iter().any(|o| o.access_lost) {
        return Err(Sync::Failed("Wrong username or password".into()));
    }
    if outcomes.iter().any(|o| o.storage_full) {
        return Err(Sync::Failed("The cloud storage is full".into()));
    }
    Ok(outcomes.iter().map(|o| o.changed.len()).sum())
}

/// What `status` shows of Syncs: when the last one went through, and what
/// went wrong in the latest.
const STATUS_FILE: &str = "status";

fn status_file(host: &dyn Host) -> PathBuf {
    host.sync_state_folder().join(STATUS_FILE)
}

/// Notes a Sync: its time if it went through, and its error, or none.
fn record(host: &dyn Host, last: Option<String>, error: Option<&str>) -> io::Result<()> {
    let last = last.or_else(|| read_status(host).0);
    let error = error.unwrap_or_default().replace('\n', " ");
    fs::create_dir_all(host.sync_state_folder())?;
    fs::write(
        status_file(host),
        format!("{}\n{error}\n", last.unwrap_or_default()),
    )
}

/// The last Sync and the latest error, each none if there is none.
fn read_status(host: &dyn Host) -> (Option<String>, Option<String>) {
    let text = fs::read_to_string(status_file(host)).unwrap_or_default();
    let mut lines = text.lines().map(|l| (!l.is_empty()).then(|| l.to_owned()));
    (lines.next().flatten(), lines.next().flatten())
}

fn status_json(host: &dyn Host) -> io::Result<Value> {
    let optional = |text: Option<String>| text.map_or(Value::Null, |t| json::string(&t));
    let Some(account) = host.load_account()? else {
        return Ok(json::object([
            ("provider", Value::Null),
            ("server", Value::Null),
            ("last-sync", Value::Null),
            ("error", Value::Null),
        ]));
    };
    let (last, error) = read_status(host);
    Ok(json::object([
        ("provider", json::string("webdav")),
        ("server", json::string(&account.url)),
        ("last-sync", optional(last)),
        ("error", optional(error)),
    ]))
}

fn status(host: &dyn Host, as_json: bool) -> Result<String, Failure> {
    let status = status_json(host)?;
    if as_json {
        return Ok(format!("{}\n", status.to_json()));
    }
    let text = |key, none: &str| {
        status
            .get(key)
            .and_then(Value::as_str)
            .unwrap_or(none)
            .to_owned()
    };
    if status.get("provider") == Some(&Value::Null) {
        return Ok("Not connected\n".into());
    }
    let mut out = format!(
        "Cloud Provider: WebDAV\nServer: {}\nLast Sync: {}\n",
        text("server", ""),
        text("last-sync", "never")
    );
    if let Some(error) = status.get("error").and_then(Value::as_str) {
        out.push_str(&format!("Error: {error}\n"));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{TestHost, run};
    use penta_base::item_id::ItemId;
    use penta_base::random::Entropy;
    use penta_cloud::{Blob, DirStorage, HttpSender};
    use std::path::Path;
    use std::sync::atomic::{AtomicBool, Ordering::SeqCst};

    fn scratch() -> PathBuf {
        std::env::temp_dir().join(format!(
            "penta-cli-{}",
            ItemId::new(&mut Entropy::from_system())
        ))
    }

    /// A Device whose WebDAV server is a directory, shared by the Devices
    /// made with the same `server`.
    struct Device {
        local: TestHost,
        root: PathBuf,
        server: PathBuf,
        /// What Connecting is refused with, if anything.
        refuse: Option<ConnectError>,
        offline: AtomicBool,
    }

    impl Device {
        fn new(server: &Path) -> Self {
            fs::create_dir_all(server).unwrap();
            let root = scratch();
            Self {
                local: TestHost::at(&root),
                root,
                server: server.to_owned(),
                refuse: None,
                offline: AtomicBool::new(false),
            }
        }

        fn storage(&self, folder: &str) -> Arc<dyn Storage> {
            Arc::new(DirStorage::open(self.server.join(folder)).unwrap())
        }
    }

    impl Drop for Device {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.root);
        }
    }

    /// A server that cannot be reached.
    struct Offline;

    impl Storage for Offline {
        fn put(&self, _: &str, _: &mut dyn Read) -> io::Result<()> {
            Err(io::Error::other("offline"))
        }
        fn get(&self, _: &str) -> io::Result<Option<Box<dyn Read + Send>>> {
            Err(io::Error::other("offline"))
        }
        fn list(&self) -> io::Result<Option<Vec<Blob>>> {
            Err(io::Error::other("offline"))
        }
        fn delete(&self, _: &str) -> io::Result<()> {
            Err(io::Error::other("offline"))
        }
    }

    impl Host for Device {
        fn sender(&self) -> Arc<dyn HttpSender> {
            self.local.sender()
        }
        fn tasks_folder(&self) -> PathBuf {
            self.local.tasks_folder()
        }
        fn sync_state_folder(&self) -> PathBuf {
            self.local.sync_state_folder()
        }
        fn load_account(&self) -> io::Result<Option<Account>> {
            self.local.load_account()
        }
        fn save_account(&self, account: &Account) -> io::Result<()> {
            self.local.save_account(account)
        }
        fn clear_account(&self) -> io::Result<()> {
            self.local.clear_account()
        }
        fn connect_webdav(
            &self,
            _: &Account,
            folder: &str,
        ) -> Result<Arc<dyn Storage>, ConnectError> {
            match self.refuse {
                Some(ConnectError::WrongCredentials) => Err(ConnectError::WrongCredentials),
                Some(_) => Err(ConnectError::NotWebDav),
                None => Ok(self.storage(folder)),
            }
        }
        fn resume_webdav(
            &self,
            _: &Account,
            folder: &str,
        ) -> Result<Arc<dyn Storage>, ConnectError> {
            if self.offline.load(SeqCst) {
                return Ok(Arc::new(Offline));
            }
            Ok(self.storage(folder))
        }
        fn prompt_password(&self, _: &str) -> io::Result<String> {
            Ok("typed".into())
        }
    }

    struct Ran {
        code: u8,
        out: String,
        err: String,
    }

    fn penta(host: &dyn Host, args: &[&str], stdin: &str) -> Ran {
        let args: Vec<String> = args.iter().map(|a| a.to_string()).collect();
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let mut stdin = io::Cursor::new(stdin.to_owned());
        let code = run(&args, &mut stdin, &mut out, &mut err, host);
        Ran {
            code,
            out: String::from_utf8(out).unwrap(),
            err: String::from_utf8(err).unwrap(),
        }
    }

    const CONNECT: &[&str] = &[
        "cloud",
        "connect",
        "--provider",
        "webdav",
        "--url",
        "https://dav.example/x",
        "--user",
        "me",
        "--password-stdin",
    ];

    fn connected(device: &Device) {
        let ran = penta(device, CONNECT, "secret\n");
        assert_eq!(ran.code, 0, "{}", ran.err);
    }

    fn titles(device: &Device) -> String {
        penta(device, &["tasks", "list"], "").out
    }

    #[test]
    fn connect_refuses_what_it_cannot_do_with_the_apps_words() {
        let server = scratch();
        let device = Device::new(&server);
        let usage = |args: &[&str]| penta(&device, args, "secret\n").code;
        let without = |flag: &str| {
            let mut args = CONNECT.to_vec();
            let at = args.iter().position(|a| *a == flag).unwrap();
            args.drain(at..at + 2);
            args
        };
        assert_eq!(
            usage(
                &CONNECT
                    .iter()
                    .map(|a| if *a == "webdav" { "gdrive" } else { a })
                    .collect::<Vec<_>>()
            ),
            2
        );
        assert_eq!(usage(&without("--url")), 2);
        assert_eq!(usage(&without("--user")), 2);
        let mut with_password = CONNECT.to_vec();
        with_password.extend(["--password", "secret"]);
        let ran = penta(&device, &with_password, "");
        assert_eq!(ran.code, 2);
        assert!(ran.err.contains("unknown option --password"), "{}", ran.err);

        // The real WebDAV storage refuses http before any request.
        let real = TestHost::at(scratch());
        let http: Vec<_> = CONNECT
            .iter()
            .map(|a| {
                if a.starts_with("https") {
                    "http://dav.example"
                } else {
                    a
                }
            })
            .collect();
        let ran = penta(&real, &http, "secret\n");
        assert_eq!(ran.code, 1);
        assert!(
            ran.err.contains(
                "URL must start with https://, so your password never travels in plain text"
            ),
            "{}",
            ran.err
        );

        for (refuse, message) in [
            (ConnectError::WrongCredentials, "Wrong username or password"),
            (ConnectError::NotWebDav, "Not a WebDAV server"),
        ] {
            let mut refusing = Device::new(&server);
            refusing.refuse = Some(refuse);
            let ran = penta(&refusing, CONNECT, "wrong\n");
            assert_eq!(
                (ran.code, ran.err.as_str()),
                (1, &*format!("penta: {message}\n"))
            );
            assert_eq!(refusing.load_account().unwrap(), None);
        }
    }

    #[test]
    fn connect_keeps_a_private_account_and_merges_both_ways() {
        let server = scratch();
        let (a, b) = (Device::new(&server), Device::new(&server));
        penta(&a, &["tasks", "new", "From A"], "");
        penta(&b, &["tasks", "new", "From B"], "");
        let ran = penta(&a, CONNECT, "secret\n");
        assert_eq!((ran.code, ran.err.as_str()), (0, ""));
        assert!(
            ran.out
                .starts_with("Connected to https://dav.example/x\nSynced; "),
            "{}",
            ran.out
        );
        let account = a.load_account().unwrap().unwrap();
        assert_eq!(
            (
                account.url.as_str(),
                account.user.as_str(),
                account.password.as_str()
            ),
            ("https://dav.example/x", "me", "secret")
        );
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = fs::metadata(a.root.join("webdav-account"))
                .unwrap()
                .permissions()
                .mode();
            assert_eq!(mode & 0o777, 0o600);
        }

        connected(&b);
        for title in ["From A", "From B"] {
            assert!(titles(&b).contains(title), "{}", titles(&b));
        }
        assert_eq!(penta(&a, &["sync"], "").code, 0);
        for title in ["From A", "From B"] {
            assert!(titles(&a).contains(title), "{}", titles(&a));
        }
        fs::remove_dir_all(server).unwrap();
    }

    #[test]
    fn connect_asks_for_the_password_without_stdin_and_connects_only_once() {
        let server = scratch();
        let device = Device::new(&server);
        let prompted = &CONNECT[..CONNECT.len() - 1];
        assert_eq!(penta(&device, prompted, "").code, 0);
        assert_eq!(device.load_account().unwrap().unwrap().password, "typed");
        let again = penta(&device, prompted, "");
        assert_eq!(again.code, 1);
        assert!(again.err.contains("already connected"), "{}", again.err);
        fs::remove_dir_all(server).unwrap();
    }

    #[test]
    fn disconnect_forgets_the_account_and_sync_state_and_keeps_the_tasks() {
        let server = scratch();
        let device = Device::new(&server);
        penta(&device, &["tasks", "new", "Keep me"], "");
        connected(&device);
        let ran = penta(&device, &["cloud", "disconnect"], "");
        assert_eq!(ran.code, 0);
        assert_eq!(device.load_account().unwrap(), None);
        assert!(!device.sync_state_folder().exists());
        assert!(titles(&device).contains("Keep me"));
        assert_eq!(
            penta(&device, &["cloud", "status"], "").out,
            "Not connected\n"
        );
        assert_eq!(penta(&device, &["cloud", "disconnect"], "").code, 0);
        fs::remove_dir_all(server).unwrap();
    }

    #[test]
    fn status_shows_provider_server_last_sync_and_error() {
        let server = scratch();
        let device = Device::new(&server);
        let none = penta(&device, &["cloud", "status", "--json"], "");
        assert_eq!(
            json::parse(&none.out).unwrap().to_json(),
            r#"{"error":null,"last-sync":null,"provider":null,"server":null}"#
        );
        connected(&device);
        let text = penta(&device, &["cloud", "status"], "").out;
        assert!(
            text.starts_with(
                "Cloud Provider: WebDAV\nServer: https://dav.example/x\nLast Sync: 20"
            ),
            "{text}"
        );
        assert!(!text.contains("Error"));
        let synced = json::parse(&penta(&device, &["cloud", "status", "--json"], "").out).unwrap();
        let last = synced
            .get("last-sync")
            .unwrap()
            .as_str()
            .unwrap()
            .to_owned();
        assert_eq!(synced.get("error"), Some(&Value::Null));

        device.offline.store(true, SeqCst);
        let failed = penta(&device, &["sync"], "");
        assert_eq!((failed.code, failed.err.as_str()), (1, "penta: offline\n"));
        let after = json::parse(&penta(&device, &["cloud", "status", "--json"], "").out).unwrap();
        assert_eq!(after.get("error").unwrap().as_str(), Some("offline"));
        assert_eq!(
            after.get("last-sync").unwrap().as_str(),
            Some(last.as_str())
        );
        assert!(
            penta(&device, &["cloud", "status"], "")
                .out
                .ends_with("Error: offline\n")
        );
        fs::remove_dir_all(server).unwrap();
    }

    #[test]
    fn sync_reports_what_it_did_or_fails_with_exit_1() {
        let server = scratch();
        let (a, b) = (Device::new(&server), Device::new(&server));
        let ran = penta(&a, &["sync", "--json"], "");
        assert_eq!(ran.code, 1);
        assert!(ran.out.contains("not connected"), "{}", ran.out);

        connected(&a);
        connected(&b);
        assert_eq!(
            penta(&a, &["sync"], "").out,
            "Synced; nothing changed on this Device\n"
        );
        penta(&b, &["tasks", "new", "Later"], "");
        assert_eq!(penta(&b, &["sync"], "").code, 0);
        let ran = penta(&a, &["sync", "--json"], "");
        let changed = json::parse(&ran.out)
            .unwrap()
            .get("changed")
            .unwrap()
            .as_u64()
            .unwrap();
        assert!(changed >= 1, "{}", ran.out);
        assert_eq!(penta(&a, &["sync", "extra"], "").code, 2);
        fs::remove_dir_all(server).unwrap();
    }

    #[test]
    fn sync_while_another_runs_is_busy_and_notes_nothing() {
        let server = scratch();
        let device = Device::new(&server);
        connected(&device);
        let before = read_status(&device);
        let lock = fs::File::create(device.sync_state_folder().join("Tasks/lock")).unwrap();
        lock.lock().unwrap();
        let ran = penta(&device, &["sync"], "");
        assert_eq!((ran.code, ran.out.as_str()), (1, ""));
        assert!(ran.err.contains("another Sync is running"), "{}", ran.err);
        assert_eq!(read_status(&device), before);
        fs::remove_dir_all(server).unwrap();
    }

    #[test]
    fn every_changing_command_syncs_so_another_device_sees_it() {
        let server = scratch();
        let (a, b) = (Device::new(&server), Device::new(&server));
        connected(&a);
        connected(&b);
        let id = penta(&a, &["tasks", "new", "Made", "--json"], "").out;
        let id = json::parse(&id)
            .unwrap()
            .get("id")
            .unwrap()
            .as_str()
            .unwrap()
            .to_owned();
        let seen = |device: &Device| {
            assert_eq!(penta(device, &["sync"], "").code, 0);
            titles(device)
        };
        assert!(seen(&b).contains("Made"));
        assert_eq!(
            penta(&a, &["tasks", "edit", &id, "--title", "Edited"], "").code,
            0
        );
        assert!(seen(&b).contains("Edited"));
        assert_eq!(penta(&a, &["tasks", "done", &id], "").code, 0);
        assert!(!seen(&b).contains("Edited"));
        let id = penta(&a, &["tasks", "new", "Again", "--json"], "").out;
        let id = json::parse(&id)
            .unwrap()
            .get("id")
            .unwrap()
            .as_str()
            .unwrap()
            .to_owned();
        seen(&b);
        assert_eq!(penta(&a, &["tasks", "reject", &id], "").code, 0);
        assert!(!seen(&b).contains("Again"));
        fs::remove_dir_all(server).unwrap();
    }

    #[test]
    fn a_failed_or_busy_sync_keeps_the_change_and_exits_1() {
        let server = scratch();
        let device = Device::new(&server);
        connected(&device);

        device.offline.store(true, SeqCst);
        let ran = penta(&device, &["tasks", "new", "Kept"], "");
        assert_eq!(ran.code, 1);
        assert_eq!(ran.out.lines().count(), 1, "the Item ID is still printed");
        assert_eq!(ran.err, "penta: saved, but not Synced: offline\n");
        assert!(titles(&device).contains("Kept"));

        let ran = penta(&device, &["tasks", "new", "Json", "--json"], "");
        assert_eq!(ran.code, 1);
        let report = json::parse(&ran.out).unwrap();
        assert!(
            report
                .get("error")
                .unwrap()
                .as_str()
                .unwrap()
                .contains("offline")
        );
        let title = report.get("result").unwrap().get("title").unwrap();
        assert_eq!(title.as_str(), Some("Json"));

        device.offline.store(false, SeqCst);
        let lock = fs::File::create(device.sync_state_folder().join("Tasks/lock")).unwrap();
        lock.lock().unwrap();
        let ran = penta(&device, &["tasks", "new", "Busy"], "");
        assert_eq!(ran.code, 1);
        assert!(ran.err.contains("another Sync is running"), "{}", ran.err);
        assert!(titles(&device).contains("Busy"));
        fs::remove_dir_all(server).unwrap();
    }

    #[test]
    fn read_only_commands_never_sync() {
        let server = scratch();
        let device = Device::new(&server);
        connected(&device);
        let id = penta(&device, &["tasks", "new", "A", "--json"], "").out;
        let id = json::parse(&id)
            .unwrap()
            .get("id")
            .unwrap()
            .as_str()
            .unwrap()
            .to_owned();
        device.offline.store(true, SeqCst);
        for args in [
            &["tasks", "list"][..],
            &["tasks", "show", &id],
            &["tasks", "schema"],
            &["tasks", "new", "--help"],
            &["cloud", "status"],
        ] {
            let ran = penta(&device, args, "");
            assert_eq!((ran.code, ran.err.as_str()), (0, ""), "{args:?}");
        }
        fs::remove_dir_all(server).unwrap();
    }
}
