//! The `penta` CLI (ADR-0043) of the UniFFI library: the app runs it when its
//! executable gets a subcommand. The logic lives in `penta-cli`.

use std::io;
use std::path::PathBuf;
use std::sync::Arc;

use penta_cli::Account;
use penta_cloud::HttpSender;

use crate::transport::{HttpTransport, TransportSender};

/// The WebDAV account of the Connection.
#[derive(Debug, uniffi::Record)]
pub struct CliAccount {
    pub url: String,
    pub user: String,
    pub password: String,
}

/// What the CLI needs of the platform; implemented by the app over its own
/// folders and credentials. See [`penta_cli::Host`].
#[uniffi::export(with_foreign)]
pub trait CliHost: Send + Sync {
    /// The folder of the Task files.
    fn tasks_folder(&self) -> String;
    /// The folder of the Sync state.
    fn sync_state_folder(&self) -> String;
    /// All of standard input, to its end. Called only by a command that
    /// reads it, at most once.
    fn read_stdin(&self) -> Vec<u8>;
    /// The saved account, if there is one.
    fn load_account(&self) -> Option<CliAccount>;
    /// What the CLI sends HTTP with. Called only by a command that talks to a
    /// server, so that any other need not create it; it must be the app's one.
    fn transport(&self) -> Arc<dyn HttpTransport>;
    /// False if the account could not be kept.
    fn save_account(&self, account: CliAccount) -> bool;
    /// Forgets the account; fine if there is none.
    fn clear_account(&self);
}

/// How a run of the CLI ended.
#[derive(Debug, uniffi::Record)]
pub struct CliOutput {
    /// The exit code: 0 for success, 1 for a failure, 2 for a usage error.
    pub code: u8,
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
}

/// Runs the command `args` (without the program name) and returns what it
/// printed and its exit code.
#[uniffi::export]
pub fn run_cli(args: Vec<String>, host: Arc<dyn CliHost>) -> CliOutput {
    let (mut stdout, mut stderr) = (Vec::new(), Vec::new());
    let mut stdin = LazyStdin {
        host: Arc::clone(&host),
        read: None,
    };
    let code = penta_cli::run(
        &args,
        &mut stdin,
        &mut stdout,
        &mut stderr,
        &ForeignHost(host),
    );
    CliOutput {
        code,
        stdout,
        stderr,
    }
}

/// Standard input, taken from the app only once a command reads it. Taken up
/// front, it would wait for the end of an input a script keeps open, and
/// swallow what a `while read` loop meant for its next rounds.
struct LazyStdin {
    host: Arc<dyn CliHost>,
    read: Option<io::Cursor<Vec<u8>>>,
}

impl io::Read for LazyStdin {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let host = &self.host;
        (self.read)
            .get_or_insert_with(|| io::Cursor::new(host.read_stdin()))
            .read(buf)
    }
}

/// Lets the CLI use the app's host.
struct ForeignHost(Arc<dyn CliHost>);

impl penta_cli::Host for ForeignHost {
    fn tasks_folder(&self) -> PathBuf {
        self.0.tasks_folder().into()
    }

    fn sync_state_folder(&self) -> PathBuf {
        self.0.sync_state_folder().into()
    }

    fn load_account(&self) -> io::Result<Option<Account>> {
        Ok(self.0.load_account().map(|a| Account {
            url: a.url,
            user: a.user,
            password: a.password,
        }))
    }

    fn save_account(&self, account: &Account) -> io::Result<()> {
        let kept = self.0.save_account(CliAccount {
            url: account.url.clone(),
            user: account.user.clone(),
            password: account.password.clone(),
        });
        kept.then_some(())
            .ok_or_else(|| io::Error::other("the account could not be saved"))
    }

    fn sender(&self) -> Arc<dyn HttpSender> {
        Arc::new(TransportSender(self.0.transport()))
    }

    fn clear_account(&self) -> io::Result<()> {
        self.0.clear_account();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    /// A Host in a folder, whose standard input must not be read.
    struct TempHost(PathBuf);

    impl CliHost for TempHost {
        fn read_stdin(&self) -> Vec<u8> {
            panic!("a command that takes no input read stdin")
        }
        fn tasks_folder(&self) -> String {
            self.0.join("Tasks").to_string_lossy().into_owned()
        }
        fn sync_state_folder(&self) -> String {
            self.0.join("Sync").to_string_lossy().into_owned()
        }
        fn transport(&self) -> Arc<dyn HttpTransport> {
            panic!("a command that sends nothing made a transport")
        }
        fn load_account(&self) -> Option<CliAccount> {
            None
        }
        fn save_account(&self, _: CliAccount) -> bool {
            true
        }
        fn clear_account(&self) {}
    }

    /// Runs `args`; a command that reads stdin panics.
    fn run(root: &Path, args: &[&str]) -> CliOutput {
        let args = args.iter().map(|a| a.to_string()).collect();
        run_cli(args, Arc::new(TempHost(root.to_path_buf())))
    }

    #[test]
    fn a_task_made_through_the_bindings_is_listed() {
        let root = std::env::temp_dir().join(format!("penta-bindings-cli-{}", std::process::id()));
        assert_eq!(run(&root, &["tasks", "new", "Buy milk"]).code, 0);

        let listed = run(&root, &["tasks", "list"]);
        assert_eq!(listed.code, 0);
        assert!(
            String::from_utf8(listed.stdout)
                .unwrap()
                .contains("Buy milk")
        );
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn a_usage_error_comes_back_as_code_2_on_stderr() {
        let root = std::env::temp_dir().join(format!("penta-bindings-cli2-{}", std::process::id()));
        let out = run(&root, &["tasks", "bogus"]);
        assert_eq!(out.code, 2);
        assert!(!out.stderr.is_empty());
    }
}
