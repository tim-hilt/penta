//! The Host of the tests: a Device of its own in a folder.

use std::fs;
use std::io::{self, Write};
use std::path::PathBuf;
use std::sync::Arc;

use penta_cloud::HttpSender;
use penta_cloud::test_sender::TcpSender;

use crate::{Account, Host};

/// The Host of the tests: folders under `root`, the account in a file only the
/// user can read.
pub struct TestHost {
    root: PathBuf,
    editor: Option<String>,
}

impl TestHost {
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

    fn account_file(&self) -> PathBuf {
        self.root.join(Self::ACCOUNT_FILE)
    }
}

impl Host for TestHost {
    fn sender(&self) -> Arc<dyn HttpSender> {
        Arc::new(TcpSender::new())
    }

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
        let host = TestHost::at(&root);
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
