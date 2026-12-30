//! The Host: everything the CLI needs from the platform it runs on.

use std::io::{self, IsTerminal};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::Arc;

use penta_cloud::{ConnectError, HttpSender, Storage, WebDavStorage};

/// The WebDAV account a Device Syncs with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Account {
    pub url: String,
    pub user: String,
    pub password: String,
}

/// The only platform seam of the CLI. On Apple the app implements it over its
/// own folders and credentials; the tests use `TestHost`.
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
    /// What the CLI sends its HTTP with. Called only by a command that talks to
    /// a server, so that any other creates no session.
    fn sender(&self) -> Arc<dyn HttpSender>;
    /// Connects to the cloud folder `folder` on the WebDAV server of
    /// `account`, checking the server (see `WebDavStorage::connect`).
    fn connect_webdav(
        &self,
        account: &Account,
        folder: &str,
    ) -> Result<Arc<dyn Storage>, ConnectError> {
        let storage = WebDavStorage::connect(
            &account.url,
            &account.user,
            &account.password,
            folder,
            self.sender(),
        )?;
        Ok(Arc::new(storage))
    }
    /// The storage of a server that was connected before; contacts nobody.
    fn resume_webdav(
        &self,
        account: &Account,
        folder: &str,
    ) -> Result<Arc<dyn Storage>, ConnectError> {
        let storage = WebDavStorage::resume(
            &account.url,
            &account.user,
            &account.password,
            folder,
            self.sender(),
        )?;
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
