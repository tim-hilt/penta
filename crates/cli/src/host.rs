//! The Host: everything the CLI needs from the platform it runs on.

use std::fs;
use std::io::{self, IsTerminal, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::Arc;

use penta_cloud::{ConnectError, Storage, WebDavStorage};

/// The WebDAV account a Device Syncs with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Account {
    pub url: String,
    pub user: String,
    pub password: String,
}

/// The only platform seam of the CLI. On Apple the app implements it over its
/// own folders and credentials; `StandaloneHost` is the one for everywhere else.
pub trait Host {
    /// The folder of the Task files; the CLI creates it if needed. It is the
    /// `Tasks` folder in the root that holds the folders of all Contexts,
    /// which Sync fills too.
    fn tasks_folder(&self) -> PathBuf;
    /// The folder of the Sync state; Disconnect deletes it whole.
    fn sync_state_folder(&self) -> PathBuf;
    /// The saved account, if there is one.
    fn load_account(&self) -> io::Result<Option<Account>>;
    fn save_account(&self, account: &Account) -> io::Result<()>;
    /// Forgets the account; fine if there is none.
    fn clear_account(&self) -> io::Result<()>;
    /// Connects to the cloud folder `folder` on the WebDAV server of
    /// `account`, checking the server (see `WebDavStorage::connect`).
    fn connect_webdav(
        &self,
        account: &Account,
        folder: &str,
    ) -> Result<Arc<dyn Storage>, ConnectError> {
        let storage =
            WebDavStorage::connect(&account.url, &account.user, &account.password, folder)?;
        Ok(Arc::new(storage))
    }
    /// The storage of a server that was connected before; contacts nobody.
    fn resume_webdav(
        &self,
        account: &Account,
        folder: &str,
    ) -> Result<Arc<dyn Storage>, ConnectError> {
        let storage =
            WebDavStorage::resume(&account.url, &account.user, &account.password, folder)?;
        Ok(Arc::new(storage))
    }
    /// Asks the user for the password with `prompt`, without echoing it.
    /// Fails where there is no terminal to ask on.
    fn prompt_password(&self, prompt: &str) -> io::Result<String> {
        prompt_without_echo(prompt)
    }
    /// The shell command that edits the file whose path it gets appended as
    /// an argument, or none if there is no editor to run. By default `$VISUAL`
    /// or `$EDITOR`, but only while standard input is a terminal: an editor
    /// run by a script would wait forever.
    fn editor(&self) -> Option<String> {
        editor_from_environment()
    }
}

fn editor_from_environment() -> Option<String> {
    let var = |name| std::env::var(name).ok().filter(|v| !v.trim().is_empty());
    let editor = var("VISUAL").or_else(|| var("EDITOR"));
    editor.filter(|_| io::stdin().is_terminal())
}

/// Reads a line from the terminal with echo off, by `stty`.
fn prompt_without_echo(prompt: &str) -> io::Result<String> {
    if !io::stdin().is_terminal() {
        return Err(io::Error::other(
            "no terminal to ask for the password on; use --password-stdin",
        ));
    }
    let stty = |arg| {
        Command::new("stty")
            .arg(arg)
            .stdin(Stdio::inherit())
            .status()
    };
    eprint!("{prompt}");
    stty("-echo")?;
    let mut line = String::new();
    let read = io::stdin().read_line(&mut line);
    // Echo comes back whatever happened; the Enter the user hit was not shown.
    let restored = stty("echo");
    eprintln!();
    read?;
    restored?;
    Ok(line.trim_end_matches(['\r', '\n']).to_owned())
}

/// A Device of its own: folders under `root`, the account in a file only the
/// user can read.
pub struct StandaloneHost {
    root: PathBuf,
    editor: Option<String>,
}

impl StandaloneHost {
    const ACCOUNT_FILE: &'static str = "webdav-account";

    /// A Host without an editor.
    pub fn at(root: impl Into<PathBuf>) -> Self {
        Self {
            root: root.into(),
            editor: None,
        }
    }

    /// The same Host, editing with `editor` (see [`Host::editor`]).
    pub fn with_editor(mut self, editor: impl Into<String>) -> Self {
        self.editor = Some(editor.into());
        self
    }

    /// Under `$XDG_DATA_HOME/penta`, or `~/.local/share/penta` without it.
    pub fn from_environment() -> Self {
        let var = |name| std::env::var_os(name).filter(|v| !v.is_empty());
        let data = match var("XDG_DATA_HOME") {
            Some(dir) => PathBuf::from(dir),
            None => PathBuf::from(var("HOME").unwrap_or_default()).join(".local/share"),
        };
        let mut host = Self::at(data.join("penta"));
        host.editor = editor_from_environment();
        host
    }

    fn account_file(&self) -> PathBuf {
        self.root.join(Self::ACCOUNT_FILE)
    }
}

impl Host for StandaloneHost {
    fn editor(&self) -> Option<String> {
        self.editor.clone()
    }

    fn tasks_folder(&self) -> PathBuf {
        self.root.join("Tasks")
    }

    fn sync_state_folder(&self) -> PathBuf {
        self.root.join("Sync")
    }

    fn load_account(&self) -> io::Result<Option<Account>> {
        let text = match fs::read_to_string(self.account_file()) {
            Ok(text) => text,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(e),
        };
        let mut lines = text.lines();
        let mut next = || lines.next().map(str::to_owned);
        match (next(), next(), next()) {
            (Some(url), Some(user), Some(password)) => Ok(Some(Account {
                url,
                user,
                password,
            })),
            _ => Err(io::Error::other("the account file is damaged")),
        }
    }

    fn save_account(&self, account: &Account) -> io::Result<()> {
        fs::create_dir_all(&self.root)?;
        let mut file = fs::OpenOptions::new();
        file.write(true).create(true).truncate(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut file, 0o600);
        let mut file = file.open(self.account_file())?;
        write!(
            file,
            "{}\n{}\n{}\n",
            account.url, account.user, account.password
        )
    }

    fn clear_account(&self) -> io::Result<()> {
        match fs::remove_file(self.account_file()) {
            Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use penta_base::item_id::ItemId;
    use penta_base::random::Entropy;

    #[test]
    fn account_round_trips_in_a_private_file() {
        let root = std::env::temp_dir().join(format!(
            "penta-cli-{}",
            ItemId::new(&mut Entropy::from_system())
        ));
        let host = StandaloneHost::at(&root);
        assert_eq!(host.load_account().unwrap(), None);
        let account = Account {
            url: "https://dav.example/x".into(),
            user: "me".into(),
            password: "secret".into(),
        };
        host.save_account(&account).unwrap();
        assert_eq!(host.load_account().unwrap(), Some(account));
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = fs::metadata(root.join("webdav-account"))
                .unwrap()
                .permissions()
                .mode();
            assert_eq!(mode & 0o777, 0o600);
        }
        host.clear_account().unwrap();
        assert_eq!(host.load_account().unwrap(), None);
        fs::remove_dir_all(root).unwrap();
    }
}
