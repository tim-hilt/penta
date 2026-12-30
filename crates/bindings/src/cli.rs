//! The `penta` CLI (ADR-0043) of the app's bindings: the app runs it when its
//! executable gets a subcommand. The logic lives in `penta-cli`.

use std::io;
use std::path::PathBuf;
use std::sync::Arc;

use penta_cli::Account;
use penta_cloud::HttpSender;

use crate::transport::{
    HttpTransport, TransportAnswer, TransportError, TransportRequest, TransportSender,
};

/// What the CLI needs of the platform; implemented by the app over its own
/// folders and credentials (the callback `CliHost` of `interface/cli.bind`).
/// See [`penta_cli::Host`].
pub trait CliHost: Send + Sync {
    fn tasks_folder(&self) -> String;
    fn sync_state_folder(&self) -> String;
    /// All of standard input, to its end; called at most once.
    fn read_stdin(&self) -> Vec<u8>;
    fn load_account(&self) -> Option<Account>;
    /// Sends with the app's one sender; called only by a command that talks to a server.
    fn send(&self, request: TransportRequest) -> Result<TransportAnswer, TransportError>;
    /// False if the account could not be kept.
    fn save_account(&self, account: Account) -> bool;
    fn clear_account(&self);
}

/// How a run of the CLI ended.
#[derive(Debug)]
pub struct CliOutput {
    /// The exit code: 0 for success, 1 for a failure, 2 for a usage error.
    pub code: u8,
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
}

/// Runs the command `args` (without the program name) and returns what it
/// printed and its exit code.
pub fn run_cli(args: Vec<&str>, host: Arc<dyn CliHost>) -> CliOutput {
    let args: Vec<String> = args.into_iter().map(str::to_owned).collect();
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
        Ok(self.0.load_account())
    }

    fn save_account(&self, account: &Account) -> io::Result<()> {
        (self.0.save_account(account.clone()))
            .then_some(())
            .ok_or_else(|| io::Error::other("the account could not be saved"))
    }

    fn sender(&self) -> Arc<dyn HttpSender> {
        Arc::new(TransportSender(Arc::new(HostTransport(Arc::clone(
            &self.0,
        )))))
    }

    fn clear_account(&self) -> io::Result<()> {
        self.0.clear_account();
        Ok(())
    }
}

/// The host's `send` as the transport that `TransportSender` turns into an
/// `HttpSender`; goes with the `uniffi` transport (ticket 27).
struct HostTransport(Arc<dyn CliHost>);

impl HttpTransport for HostTransport {
    fn send(&self, request: TransportRequest) -> Result<TransportAnswer, TransportError> {
        self.0.send(request)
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
        fn send(&self, _: TransportRequest) -> Result<TransportAnswer, TransportError> {
            panic!("a command that sends nothing sent")
        }
        fn load_account(&self) -> Option<Account> {
            None
        }
        fn save_account(&self, _: Account) -> bool {
            true
        }
        fn clear_account(&self) {}
    }

    /// Runs `args`; a command that reads stdin panics.
    fn run(root: &Path, args: &[&str]) -> CliOutput {
        run_cli(args.to_vec(), Arc::new(TempHost(root.to_path_buf())))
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
