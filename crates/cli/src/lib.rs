//! The `penta` CLI (ADR-0043): one entry point, [`run`], over the Contexts.
//!
//! Every platform shares it. What differs, the folders and the account, comes
//! in through the [`Host`]. A command prints text, or with `--json` JSON
//! whose shape never changes.

mod host;
mod ids;
mod schema;
mod tasks;

use std::io::{Read, Write};

use penta_base::json;

pub use host::{Account, Host, StandaloneHost};

const HELP: &str = "\
penta: Tasks from a terminal

Usage:
  penta tasks <command> [--json]
  penta help | --help | --version

Commands:
  tasks new \"<Title>\"   Create a Task and print its Item ID
  tasks list            List the Open Tasks
  tasks show <id>       Print a whole Task
  tasks schema          Print the JSON Schema of a Task

Every command accepts --json. Try `penta tasks --help`.
";

/// Why a command did not succeed.
#[derive(Debug)]
pub(crate) enum Failure {
    /// The command line is wrong: exit code 2.
    Usage(String),
    /// The command was fine but could not be done: exit code 1.
    Failed(String),
}

impl Failure {
    fn message(&self) -> &str {
        let (Self::Usage(m) | Self::Failed(m)) = self;
        m
    }

    fn exit_code(&self) -> u8 {
        match self {
            Self::Usage(_) => 2,
            Self::Failed(_) => 1,
        }
    }
}

impl From<std::io::Error> for Failure {
    fn from(e: std::io::Error) -> Self {
        Self::Failed(e.to_string())
    }
}

impl From<penta_tasks::Error> for Failure {
    fn from(e: penta_tasks::Error) -> Self {
        Self::Failed(e.to_string())
    }
}

/// A command line split into words and `--flags`.
pub(crate) struct Args<'a> {
    pub words: Vec<&'a str>,
    flags: Vec<&'a str>,
}

impl<'a> Args<'a> {
    fn parse(args: &'a [String]) -> Self {
        let (flags, words) = args
            .iter()
            .map(String::as_str)
            .partition(|a| a.starts_with("--"));
        Self { words, flags }
    }

    pub fn has(&self, flag: &str) -> bool {
        self.flags.contains(&flag)
    }

    /// Refuses any flag that isn't `--json` or `--help`.
    fn check_flags(&self) -> Result<(), Failure> {
        match self
            .flags
            .iter()
            .find(|f| !["--json", "--help"].contains(f))
        {
            Some(flag) => Err(Failure::Usage(format!("unknown option {flag}"))),
            None => Ok(()),
        }
    }
}

/// Runs the command `args` (without the program name) and returns the exit
/// code: 0 for success, 1 for a failure, 2 for a usage error. Output goes to
/// `stdout`; errors go to `stderr`, or with `--json` to `stdout` as
/// `{"error": …}`.
pub fn run(
    args: &[String],
    _stdin: &mut dyn Read,
    stdout: &mut dyn Write,
    stderr: &mut dyn Write,
    host: &dyn Host,
) -> u8 {
    let args = Args::parse(args);
    match dispatch(&args, host) {
        Ok(text) => {
            let _ = stdout.write_all(text.as_bytes());
            0
        }
        Err(failure) if args.has("--json") => {
            let error = json::object([("error", json::string(failure.message()))]);
            let _ = writeln!(stdout, "{}", error.to_json());
            failure.exit_code()
        }
        Err(failure) => {
            let _ = writeln!(stderr, "penta: {}", failure.message());
            failure.exit_code()
        }
    }
}

fn dispatch(args: &Args, host: &dyn Host) -> Result<String, Failure> {
    if args.has("--version") {
        return Ok(format!("penta {}\n", env!("CARGO_PKG_VERSION")));
    }
    args.check_flags()?;
    let (words, asked_for_help) = match args.words.as_slice() {
        ["help", rest @ ..] => (rest, true),
        all => (all, args.has("--help")),
    };
    if asked_for_help || words.is_empty() {
        return help(words);
    }
    match words {
        ["tasks", rest @ ..] => tasks::run(rest, args, host),
        [other, ..] => Err(Failure::Usage(format!("unknown command {other}"))),
        [] => unreachable!("handled above"),
    }
}

fn help(words: &[&str]) -> Result<String, Failure> {
    match words {
        [] => Ok(HELP.to_owned()),
        ["tasks", rest @ ..] => tasks::help(rest),
        [other, ..] => Err(Failure::Usage(format!("unknown command {other}"))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use penta_base::item_id::ItemId;
    use penta_base::random::Entropy;
    use penta_tasks::Tasks;

    /// A Host in a temporary folder that removes itself.
    struct TempHost(StandaloneHost, std::path::PathBuf);

    impl TempHost {
        fn new() -> Self {
            let root = std::env::temp_dir().join(format!(
                "penta-cli-{}",
                ItemId::new(&mut Entropy::from_system())
            ));
            Self(StandaloneHost::at(&root), root)
        }
    }

    impl Drop for TempHost {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.1);
        }
    }

    impl std::ops::Deref for TempHost {
        type Target = StandaloneHost;
        fn deref(&self) -> &StandaloneHost {
            &self.0
        }
    }

    /// What one run printed.
    struct Ran {
        code: u8,
        out: String,
        err: String,
    }

    fn penta(host: &dyn Host, args: &[&str]) -> Ran {
        let args: Vec<String> = args.iter().map(|a| a.to_string()).collect();
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let code = run(&args, &mut std::io::empty(), &mut out, &mut err, host);
        Ran {
            code,
            out: String::from_utf8(out).unwrap(),
            err: String::from_utf8(err).unwrap(),
        }
    }

    fn parsed(text: &str) -> json::Value {
        json::parse(text).unwrap()
    }

    #[test]
    fn new_prints_the_item_id_of_a_task_that_list_shows() {
        let host = TempHost::new();
        let new = penta(&*host, &["tasks", "new", "Buy milk"]);
        assert_eq!(new.code, 0);
        let id = new.out.trim();
        assert!(ItemId::parse(id).is_some(), "{id:?}");

        let list = penta(&*host, &["tasks", "list"]);
        assert_eq!(list.code, 0);
        assert_eq!(list.out, format!("{} Buy milk\n", &id[..4]));
    }

    #[test]
    fn new_json_prints_the_task_object() {
        let host = TempHost::new();
        let new = penta(&*host, &["tasks", "new", "Buy milk", "--json"]);
        assert_eq!(new.code, 0);
        let task = parsed(&new.out);
        assert_eq!(task.get("title").unwrap().as_str(), Some("Buy milk"));
        assert_eq!(task.get("priority").unwrap().as_u64(), Some(4));
        assert_eq!(task.get("description").unwrap().as_str(), Some(""));
        assert_eq!(task.get("due"), Some(&json::Value::Null));
        assert_eq!(task.get("parent"), Some(&json::Value::Null));
        assert_eq!(task.get("tags").unwrap().as_array(), Some(&[][..]));
        assert_eq!(task.get("blocked-by").unwrap().as_array(), Some(&[][..]));
        assert!(task.get("id").unwrap().as_str().is_some());
    }

    #[test]
    fn list_shows_open_tasks_in_creation_order() {
        let host = TempHost::new();
        for title in ["First", "Second", "Third"] {
            penta(&*host, &["tasks", "new", title]);
        }
        let list = penta(&*host, &["tasks", "list"]);
        let titles: Vec<&str> = list
            .out
            .lines()
            .map(|l| l.split_once(' ').unwrap().1)
            .collect();
        assert_eq!(titles, ["First", "Second", "Third"]);

        let json = penta(&*host, &["tasks", "list", "--json"]);
        let tasks = parsed(&json.out);
        let titles: Vec<&str> = (tasks.as_array().unwrap().iter())
            .map(|t| t.get("title").unwrap().as_str().unwrap())
            .collect();
        assert_eq!(titles, ["First", "Second", "Third"]);
    }

    #[test]
    fn list_of_no_tasks_is_empty_text_and_an_empty_array() {
        let host = TempHost::new();
        assert_eq!(penta(&*host, &["tasks", "list"]).out, "");
        assert_eq!(penta(&*host, &["tasks", "list", "--json"]).out.trim(), "[]");
    }

    #[test]
    fn show_prints_the_whole_task_by_prefix() {
        let host = TempHost::new();
        let parent = penta(&*host, &["tasks", "new", "Parent", "--json"]);
        let parent = parsed(&parent.out)
            .get("id")
            .unwrap()
            .as_str()
            .unwrap()
            .to_owned();
        let tasks = Tasks::open(host.tasks_folder()).unwrap();
        tasks
            .edit(&parent, "Parent", "Some words\n", 2, &["home".into()], None)
            .unwrap();
        let sub = tasks
            .create_subtask(&parent, "Child", 4, &[], None)
            .unwrap();

        let show = penta(&*host, &["tasks", "show", &parent[..5]]);
        assert_eq!(show.code, 0, "{}", show.err);
        let (p, c) = (&parent[..4], &sub.id[..4]);
        assert_eq!(
            show.out,
            format!("{p} Parent\nPriority: p2\nTags: @home\nSubtasks: {c} Child\n\nSome words\n")
        );
        let child = penta(&*host, &["tasks", "show", c]);
        assert!(
            child.out.contains(&format!("Parent: {p} Parent\n")),
            "{}",
            child.out
        );

        let json = parsed(&penta(&*host, &["tasks", "show", p, "--json"]).out);
        assert_eq!(json.get("id").unwrap().as_str(), Some(parent.as_str()));
        assert_eq!(json.get("priority").unwrap().as_u64(), Some(2));
        let subtasks = json.get("subtasks").unwrap().as_array().unwrap();
        assert_eq!(subtasks[0].as_str(), Some(sub.id.as_str()));
    }

    #[test]
    fn show_refuses_bad_prefixes() {
        let host = TempHost::new();
        penta(&*host, &["tasks", "new", "A"]);
        let short = penta(&*host, &["tasks", "show", "abc"]);
        assert_eq!((short.code, short.out.as_str()), (2, ""));
        let unknown = penta(&*host, &["tasks", "show", "0000"]);
        assert_eq!(unknown.code, 1);
        assert_eq!(penta(&*host, &["tasks", "show"]).code, 2);
    }

    #[test]
    fn every_json_output_conforms_to_the_schema() {
        let host = TempHost::new();
        let schema = parsed(&penta(&*host, &["tasks", "schema"]).out);
        assert_eq!(
            schema.get("$schema").unwrap().as_str(),
            Some("https://json-schema.org/draft/2020-12/schema")
        );
        let new = penta(&*host, &["tasks", "new", "A", "--json"]);
        let id = parsed(&new.out)
            .get("id")
            .unwrap()
            .as_str()
            .unwrap()
            .to_owned();
        Tasks::open(host.tasks_folder())
            .unwrap()
            .create_subtask(&id, "B", 1, &["x".into()], None)
            .unwrap();
        let list = parsed(&penta(&*host, &["tasks", "list", "--json"]).out);
        let tasks = list.as_array().unwrap();
        assert_eq!(tasks.len(), 2);
        let show = parsed(&penta(&*host, &["tasks", "show", &id[..4], "--json"]).out);
        for task in tasks.iter().chain([&show, &parsed(&new.out)]) {
            assert!(schema::conforms(task, &schema), "{}", task.to_json());
        }
    }

    #[test]
    fn help_and_version_work_everywhere() {
        let host = TempHost::new();
        for args in [
            &["help"][..],
            &["--help"],
            &["tasks", "--help"],
            &["tasks", "new", "--help"],
            &["tasks", "list", "--help"],
            &["tasks", "show", "--help"],
            &["tasks", "schema", "--help"],
            &["help", "tasks", "list"],
        ] {
            let ran = penta(&*host, args);
            assert_eq!((ran.code, ran.err.as_str()), (0, ""), "{args:?}");
            assert!(ran.out.contains("penta"), "{args:?}");
        }
        let version = penta(&*host, &["--version"]);
        assert_eq!(version.code, 0);
        assert_eq!(
            version.out,
            format!("penta {}\n", env!("CARGO_PKG_VERSION"))
        );
        assert!(
            !host.tasks_folder().exists(),
            "help must not touch the Tasks"
        );
    }

    #[test]
    fn a_failure_exits_1_with_the_error_on_stderr() {
        let host = TempHost::new();
        let ran = penta(&*host, &["tasks", "new", "   "]);
        assert_eq!((ran.code, ran.out.as_str()), (1, ""));
        assert!(ran.err.starts_with("penta: "), "{}", ran.err);
    }

    #[test]
    fn a_failure_with_json_prints_the_error_on_stdout() {
        let host = TempHost::new();
        let ran = penta(&*host, &["tasks", "new", "   ", "--json"]);
        assert_eq!((ran.code, ran.err.as_str()), (1, ""));
        assert!(parsed(&ran.out).get("error").unwrap().as_str().is_some());
    }

    #[test]
    fn usage_errors_exit_2() {
        let host = TempHost::new();
        for args in [
            &["frobnicate"][..],
            &["tasks"],
            &["tasks", "frobnicate"],
            &["tasks", "new"],
            &["tasks", "new", "a", "b"],
            &["tasks", "list", "extra"],
            &["tasks", "list", "--bogus"],
        ] {
            let ran = penta(&*host, args);
            assert_eq!((ran.code, ran.out.as_str()), (2, ""), "{args:?}");
            assert!(ran.err.starts_with("penta: "), "{args:?}: {}", ran.err);
        }
        let json = penta(&*host, &["tasks", "new", "--json"]);
        assert_eq!(json.code, 2);
        assert!(parsed(&json.out).get("error").is_some());
    }
}
