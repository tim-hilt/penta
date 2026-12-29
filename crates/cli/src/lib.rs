//! The `penta` CLI (ADR-0043): one entry point, [`run`], over the Contexts.
//!
//! Every platform shares it. What differs, the folders and the account, comes
//! in through the [`Host`]. A command prints text, or with `--json` JSON
//! whose shape never changes.

mod clock;
mod cloud;
mod edit_task;
mod host;
mod ids;
mod input;
mod listing;
mod new_task;
mod schema;
mod tasks;
#[cfg(test)]
mod test_host;

use std::io::{Read, Write};

use penta_base::json;

pub use host::{Account, Host};
#[cfg(test)]
use test_host::TestHost;

const HELP: &str = "\
penta: Tasks from a terminal

Usage:
  penta tasks <command> [--json]
  penta cloud connect --provider webdav --url <url> --user <user> [--password-stdin]
  penta cloud disconnect | status
  penta sync
  penta help | --help | --version

Commands:
  tasks new \"<Title>\"   Create a Task (Quick Add Shortcuts, field flags, --json) and print its Item ID
  tasks list            List the Open Tasks, by --filter <title> and --query <q>
  tasks show <id>       Print a whole Task (--markdown: its file)
  tasks edit <id>       Change a Task by field flags, --json <patch|-> or --markdown -
  tasks done <id>       Close a Task as Done, with its Open Subtasks
  tasks reject <id>     Close a Task as Rejected, with its Open Subtasks
  tasks schema          Print the JSON Schema of a Task

  cloud connect         Connect to a WebDAV server and Sync (the password is asked for, never an argument)
  cloud disconnect      Stop Cloud Backing; every Task stays on this Device
  cloud status          Show the Cloud Provider, the server, the last Sync and any error
  sync                  Run one Sync now

When Connected, commands that change Tasks Sync afterwards; a failed Sync keeps
the change and exits 1.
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

/// Flags that take the next word as their value. `--json` does too, but only
/// a `-` (stdin) or a word starting with `{`, and `--markdown` only a `-`:
/// otherwise they ask for that output.
const WITH_VALUE: &[&str] = &[
    "--filter",
    "--query",
    "--description",
    "--priority",
    "--tag",
    "--due",
    "--parent",
    "--blocked-by",
    "--title",
    "--add-tag",
    "--remove-tag",
    "--provider",
    "--url",
    "--user",
];

/// A command line split into words and `--flags`.
pub(crate) struct Args<'a> {
    pub words: Vec<&'a str>,
    /// Each flag with its value, for those in [`WITH_VALUE`] and an input
    /// `--json` or `--markdown`.
    flags: Vec<(&'a str, Option<&'a str>)>,
}

impl<'a> Args<'a> {
    fn parse(args: &'a [String]) -> Self {
        let (mut words, mut flags) = (Vec::new(), Vec::new());
        let mut args = args.iter().map(String::as_str).peekable();
        while let Some(arg) = args.next() {
            if !arg.starts_with("--") {
                words.push(arg);
            } else if WITH_VALUE.contains(&arg) {
                flags.push((arg, args.next()));
            } else if arg == "--json" {
                let input = args.next_if(|next| *next == "-" || next.starts_with('{'));
                flags.push((arg, input));
            } else if arg == "--markdown" {
                flags.push((arg, args.next_if(|next| *next == "-")));
            } else {
                flags.push((arg, None));
            }
        }
        Self { words, flags }
    }

    pub fn has(&self, flag: &str) -> bool {
        self.flags.iter().any(|(f, _)| *f == flag)
    }

    /// The value of `flag`; none if it isn't given, a usage error if it has
    /// no value.
    pub fn value(&self, flag: &str) -> Result<Option<&'a str>, Failure> {
        match self.flags.iter().find(|(f, _)| *f == flag) {
            None => Ok(None),
            Some((_, None)) => Err(Failure::Usage(format!("{flag} needs a value"))),
            Some((_, value)) => Ok(*value),
        }
    }

    /// Every value of the repeatable `flag`, in order; a usage error if one
    /// has no value.
    pub fn values(&self, flag: &str) -> Result<Vec<&'a str>, Failure> {
        let given = self.flags.iter().filter(|(f, _)| *f == flag);
        given
            .map(|(_, v)| v.ok_or_else(|| Failure::Usage(format!("{flag} needs a value"))))
            .collect()
    }

    /// What `--json` was given to read (`-` for stdin, or the JSON itself), as
    /// opposed to a bare `--json`, which asks for JSON output.
    pub fn json_input(&self) -> Option<&'a str> {
        self.flags.iter().find(|(f, _)| *f == "--json")?.1
    }

    /// `-` if `--markdown` was given to read stdin, as opposed to a bare
    /// `--markdown`, which asks `show` for Markdown output.
    pub fn markdown_input(&self) -> Option<&'a str> {
        self.flags.iter().find(|(f, _)| *f == "--markdown")?.1
    }

    /// Refuses any flag but `--json`, `--help` and those in `takes`.
    pub fn only_flags(&self, takes: &[&str]) -> Result<(), Failure> {
        let known = |f: &str| ["--json", "--help"].contains(&f) || takes.contains(&f);
        match self.flags.iter().find(|(f, _)| !known(f)) {
            Some((flag, _)) => Err(Failure::Usage(format!("unknown option {flag}"))),
            None => Ok(()),
        }
    }
}

/// Runs the command `args` (without the program name) and returns the exit
/// code: 0 for success, 1 for a failure, 2 for a usage error. Output goes to
/// `stdout`; errors go to `stderr`, or with `--json` to `stdout` as
/// `{"error": …}`. A command that changes Tasks Syncs after saving; if that
/// fails the change stays, the exit code is 1 and the error is reported
/// beside the command's output (with `--json`: `{"error": …, "result": …}`).
pub fn run(
    args: &[String],
    stdin: &mut dyn Read,
    stdout: &mut dyn Write,
    stderr: &mut dyn Write,
    host: &dyn Host,
) -> u8 {
    let args = Args::parse(args);
    match dispatch(&args, stdin, host) {
        Ok(text) => match changes_tasks(&args).then(|| cloud::sync_after_change(host)) {
            Some(Err(failure)) => report_unsynced(&args, &text, &failure, stdout, stderr),
            _ => {
                let _ = stdout.write_all(text.as_bytes());
                0
            }
        },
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

/// Whether the command saves changes to Tasks.
fn changes_tasks(args: &Args) -> bool {
    matches!(
        args.words.as_slice(),
        ["tasks", "new" | "edit" | "done" | "reject", ..]
    ) && !args.has("--help")
}

/// Reports a change that was saved but not Synced; returns the exit code.
fn report_unsynced(
    args: &Args,
    text: &str,
    failure: &Failure,
    stdout: &mut dyn Write,
    stderr: &mut dyn Write,
) -> u8 {
    if args.has("--json") {
        let result = json::parse(text).unwrap_or_else(|_| json::string(text));
        let report = json::object([
            (
                "error",
                json::string(&format!("saved, but not Synced: {}", failure.message())),
            ),
            ("result", result),
        ]);
        let _ = writeln!(stdout, "{}", report.to_json());
    } else {
        let _ = stdout.write_all(text.as_bytes());
        let _ = writeln!(
            stderr,
            "penta: saved, but not Synced: {}",
            failure.message()
        );
    }
    failure.exit_code()
}

fn dispatch(args: &Args, stdin: &mut dyn Read, host: &dyn Host) -> Result<String, Failure> {
    if args.has("--version") {
        return Ok(format!("penta {}\n", env!("CARGO_PKG_VERSION")));
    }
    args.only_flags(&[WITH_VALUE, &["--markdown", "--password-stdin"]].concat())?;
    let (words, asked_for_help) = match args.words.as_slice() {
        ["help", rest @ ..] => (rest, true),
        all => (all, args.has("--help")),
    };
    if asked_for_help || words.is_empty() {
        return help(words);
    }
    match words {
        ["tasks", rest @ ..] => tasks::run(rest, args, stdin, host),
        ["cloud", rest @ ..] => cloud::run(rest, args, stdin, host),
        ["sync"] => cloud::sync_command(args, host),
        ["sync", ..] => Err(Failure::Usage("sync takes no arguments".into())),
        [other, ..] => Err(Failure::Usage(format!("unknown command {other}"))),
        [] => unreachable!("handled above"),
    }
}

fn help(words: &[&str]) -> Result<String, Failure> {
    match words {
        [] => Ok(HELP.to_owned()),
        ["tasks", rest @ ..] => tasks::help(rest),
        ["cloud", ..] => Ok(cloud::help().to_owned()),
        ["sync"] => Ok(cloud::HELP_SYNC.to_owned()),
        [other, ..] => Err(Failure::Usage(format!("unknown command {other}"))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use penta_base::item_id::ItemId;
    use penta_base::random::Entropy;
    use penta_tasks::{NewTask, Tasks};

    /// A Host in a temporary folder that removes itself.
    struct TempHost(TestHost, std::path::PathBuf);

    impl TempHost {
        fn new() -> Self {
            let root = std::env::temp_dir().join(format!(
                "penta-cli-{}",
                ItemId::new(&mut Entropy::from_system())
            ));
            Self(TestHost::at(&root), root)
        }

        /// One whose editor is the shell command `editor`.
        fn editing(editor: &str) -> Self {
            let mut host = Self::new();
            host.0 = TestHost::at(&host.1).with_editor(editor);
            host
        }
    }

    impl Drop for TempHost {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.1);
        }
    }

    impl std::ops::Deref for TempHost {
        type Target = TestHost;
        fn deref(&self) -> &TestHost {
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

    fn created(host: &dyn Host, args: &[&str]) -> json::Value {
        let ran = penta(host, args);
        assert_eq!(ran.code, 0, "{}", ran.err);
        parsed(&ran.out)
    }

    fn strings(task: &json::Value, key: &str) -> Vec<String> {
        let items = task.get(key).unwrap().as_array().unwrap();
        items
            .iter()
            .map(|v| v.as_str().unwrap().to_owned())
            .collect()
    }

    #[test]
    fn new_reads_quick_add_shortcuts_from_the_title() {
        let host = TempHost::new();
        let task = created(
            &*host,
            &[
                "tasks",
                "new",
                "Call mum p1 @family 2030-05-06 18:00",
                "--json",
            ],
        );
        assert_eq!(task.get("title").unwrap().as_str(), Some("Call mum"));
        assert_eq!(task.get("priority").unwrap().as_u64(), Some(1));
        assert_eq!(strings(&task, "tags"), ["family"]);
        let due = task.get("due").unwrap().as_str().unwrap();
        assert!(due.starts_with("2030-05-06T18:00"), "{due}");
    }

    #[test]
    fn new_flags_override_shortcuts() {
        let host = TempHost::new();
        let task = created(
            &*host,
            &[
                "tasks",
                "new",
                "Call p1 @a 2030-05-06",
                "--priority",
                "3",
                "--tag",
                "b",
                "--tag",
                "c",
                "--due",
                "2031-01-02",
                "--description",
                "Words",
                "--json",
            ],
        );
        assert_eq!(task.get("priority").unwrap().as_u64(), Some(3));
        assert_eq!(strings(&task, "tags"), ["b", "c"]);
        assert_eq!(task.get("due").unwrap().as_str(), Some("2031-01-02"));
        assert_eq!(task.get("description").unwrap().as_str(), Some("Words"));
    }

    #[test]
    fn new_tags_raise_their_relevance() {
        let host = TempHost::new();
        penta(&*host, &["tasks", "new", "A @work"]);
        penta(&*host, &["tasks", "new", "B", "--tag", "work"]);
        let tasks = Tasks::open(host.tasks_folder()).unwrap();
        assert_eq!(tasks.tags().relevance("work"), 2);
    }

    #[test]
    fn new_parent_and_blockers_are_looked_up_by_prefix() {
        let host = TempHost::new();
        let a = created(&*host, &["tasks", "new", "A", "--json"]);
        let b = created(&*host, &["tasks", "new", "B", "--json"]);
        let (a, b) = (
            a.get("id").unwrap().as_str().unwrap(),
            b.get("id").unwrap().as_str().unwrap(),
        );
        let first = created(
            &*host,
            &["tasks", "new", "First", "--parent", &a[..4], "--json"],
        );
        let last = created(
            &*host,
            &[
                "tasks",
                "new",
                "Last",
                "--parent",
                &a[..5],
                "--blocked-by",
                &b[..4],
                "--json",
            ],
        );
        assert_eq!(last.get("parent").unwrap().as_str(), Some(a));
        assert_eq!(strings(&last, "blocked-by"), [b]);
        let shown = created(&*host, &["tasks", "show", &a[..4], "--json"]);
        let first = first.get("id").unwrap().as_str().unwrap();
        let last = last.get("id").unwrap().as_str().unwrap();
        assert_eq!(strings(&shown, "subtasks"), [first, last]);
    }

    #[test]
    fn new_with_an_unknown_parent_or_blocker_makes_no_task() {
        let host = TempHost::new();
        let a = created(&*host, &["tasks", "new", "A", "--json"]);
        let a = a.get("id").unwrap().as_str().unwrap();
        for flags in [
            &["--parent", "0000"][..],
            &["--blocked-by", "0000"],
            // Refused by the Tasks only once the Task exists.
            &["--parent", &a[..4], "--blocked-by", &a[..4]],
        ] {
            let args = [&["tasks", "new", "X"], flags].concat();
            assert_eq!(penta(&*host, &args).code, 1, "{flags:?}");
        }
        assert_eq!(penta(&*host, &["tasks", "list"]).out.lines().count(), 1);
    }

    #[test]
    fn new_json_creates_from_the_task_object_inline_or_from_stdin() {
        let host = TempHost::new();
        let object = r#"{"title":"p1 Plain","description":"D","priority":2,"tags":["x"],"due":"2030-05-06","parent":null,"blocked-by":[]}"#;
        let inline = created(&*host, &["tasks", "new", "--json", object]);
        assert_eq!(inline.get("title").unwrap().as_str(), Some("p1 Plain"));
        assert_eq!(inline.get("priority").unwrap().as_u64(), Some(2));
        assert_eq!(strings(&inline, "tags"), ["x"]);
        assert_eq!(inline.get("due").unwrap().as_str(), Some("2030-05-06"));

        let args: Vec<String> = ["tasks", "new", "--json", "-"].map(String::from).to_vec();
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let mut stdin = std::io::Cursor::new(r#"{"title":"From stdin"}"#);
        assert_eq!(run(&args, &mut stdin, &mut out, &mut err, &*host), 0);
        let task = parsed(std::str::from_utf8(&out).unwrap());
        assert_eq!(task.get("title").unwrap().as_str(), Some("From stdin"));
        assert_eq!(task.get("priority").unwrap().as_u64(), Some(4));
    }

    #[test]
    fn new_refused_makes_no_task() {
        let host = TempHost::new();
        for args in [
            &["tasks", "new", "A", "--json", "{}"][..],
            &["tasks", "new", "--json", r#"{"title":"A","id":"x"}"#],
            &["tasks", "new", "--json", r#"{"title":"A","x":1}"#],
            &["tasks", "new", "--json", r#"{"title":"A","priority":"1"}"#],
            &["tasks", "new", "--json", r#"{"title":"A","tags":[1]}"#],
            &["tasks", "new", "--json", r#"{"title":"A","tags":["a b/"]}"#],
            &["tasks", "new", "--json", r#"{"title":" "}"#],
            &["tasks", "new", "--json", r#"{"title":"A"}"#, "--tag", "x"],
            &["tasks", "new", "--json", r#"{"title":"A""#],
        ] {
            let ran = penta(&*host, args);
            assert_eq!(ran.code, 2, "{args:?}");
            assert!(parsed(&ran.out).get("error").is_some(), "{args:?}");
        }
        assert_eq!(penta(&*host, &["tasks", "new", "p1 @a"]).code, 2);
        assert_eq!(penta(&*host, &["tasks", "list"]).out, "");
    }

    fn penta_with(host: &dyn Host, args: &[&str], stdin: &str) -> Ran {
        let args: Vec<String> = args.iter().map(|a| a.to_string()).collect();
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let mut stdin = std::io::Cursor::new(stdin.to_owned());
        let code = run(&args, &mut stdin, &mut out, &mut err, host);
        Ran {
            code,
            out: String::from_utf8(out).unwrap(),
            err: String::from_utf8(err).unwrap(),
        }
    }

    /// The Task `prefix` as `show --json` prints it.
    fn shown(host: &dyn Host, prefix: &str) -> json::Value {
        created(host, &["tasks", "show", prefix, "--json"])
    }

    fn id_of(task: &json::Value) -> String {
        task.get("id").unwrap().as_str().unwrap().to_owned()
    }

    #[test]
    fn edit_flags_change_their_field_and_nothing_else() {
        let host = TempHost::new();
        let new = [
            "tasks",
            "new",
            "Old p2 @a 2030-05-06",
            "--description",
            "D",
            "--json",
        ];
        for (flags, field, value) in [
            (&["--title", "New"][..], "title", r#""New""#),
            (&["--description", "Other"], "description", r#""Other""#),
            (&["--priority", "1"], "priority", "1"),
            (&["--due", "2031-01-02"], "due", r#""2031-01-02""#),
            (&["--add-tag", "b"], "tags", r#"["a","b"]"#),
            (&["--remove-tag", "a"], "tags", "[]"),
        ] {
            let task = created(&*host, &new);
            let id = id_of(&task);
            let args = [&["tasks", "edit", &id[..4], "--json"][..], flags].concat();
            let after = created(&*host, &args);
            let mut expected = task.to_json();
            let (old, new) = (task.get(field).unwrap().to_json(), value);
            assert_eq!(after.get(field).unwrap().to_json(), new, "{flags:?}");
            expected = expected.replacen(
                &format!("\"{field}\":{old}"),
                &format!("\"{field}\":{new}"),
                1,
            );
            assert_eq!(after.to_json(), expected, "{flags:?} changed more");
        }
    }

    #[test]
    fn edit_due_none_clears_the_due_date() {
        let host = TempHost::new();
        let id = id_of(&created(
            &*host,
            &["tasks", "new", "A 2030-05-06", "--json"],
        ));
        let after = created(&*host, &["tasks", "edit", &id, "--due", "none", "--json"]);
        assert!(matches!(after.get("due").unwrap(), json::Value::Null));
        assert_eq!(penta(&*host, &["tasks", "edit", &id, "--due", "x"]).code, 2);
    }

    #[test]
    fn edit_adding_a_tag_raises_its_relevance_and_removing_one_does_not() {
        let host = TempHost::new();
        let id = id_of(&created(&*host, &["tasks", "new", "A", "--json"]));
        penta(&*host, &["tasks", "edit", &id, "--add-tag", "work"]);
        let tasks = Tasks::open(host.tasks_folder()).unwrap();
        assert_eq!(tasks.tags().relevance("work"), 1);
        penta(&*host, &["tasks", "edit", &id, "--remove-tag", "work"]);
        assert_eq!(tasks.tags().relevance("work"), 1);
        assert!(strings(&shown(&*host, &id), "tags").is_empty());
    }

    #[test]
    fn edit_parent_and_blockers_by_prefix() {
        let host = TempHost::new();
        let a = id_of(&created(&*host, &["tasks", "new", "A", "--json"]));
        let b = id_of(&created(&*host, &["tasks", "new", "B", "--json"]));
        let after = created(
            &*host,
            &["tasks", "edit", &b, "--parent", &a[..4], "--json"],
        );
        assert_eq!(after.get("parent").unwrap().as_str(), Some(a.as_str()));
        let after = created(&*host, &["tasks", "edit", &b, "--parent", "none", "--json"]);
        assert!(matches!(after.get("parent").unwrap(), json::Value::Null));
        let after = created(
            &*host,
            &["tasks", "edit", &b, "--blocked-by", &a[..4], "--json"],
        );
        assert_eq!(strings(&after, "blocked-by"), [a.as_str()]);
        let after = created(
            &*host,
            &["tasks", "edit", &b, "--blocked-by", "none", "--json"],
        );
        assert!(strings(&after, "blocked-by").is_empty());
    }

    #[test]
    fn edit_refused_changes_leave_the_task_as_it_was() {
        let host = TempHost::new();
        let a = id_of(&created(&*host, &["tasks", "new", "A", "--json"]));
        let b = id_of(&created(&*host, &["tasks", "new", "B", "--json"]));
        let before = shown(&*host, &a).to_json();
        for args in [
            &["--title", " "][..],
            &["--priority", "5"],
            &["--add-tag", "a b"],
            &["--parent", "0000"],
            &["--title", "X", "--blocked-by", &b[..4], "--parent", &a[..4]],
            &["--json", r#"{"title":"X","id":"other"}"#],
            &["--json", r#"{"title":"X","priority":"1"}"#],
            &["--json", r#"{"title":"X","subtasks":[]}"#],
            &["--json", r#"{"description":null}"#],
            &["--json", r#"{"title":"X""#],
            &["--markdown", "-", "--title", "X"],
            &[],
        ] {
            let args = [&["tasks", "edit", &a[..4]][..], args].concat();
            let ran = penta(&*host, &args);
            assert!(ran.code >= 1, "{args:?}");
            assert_eq!(shown(&*host, &a).to_json(), before, "{args:?}");
        }
        // Refused only once the Task exists: rolled back.
        penta(&*host, &["tasks", "edit", &b, "--blocked-by", &a]);
        let before = shown(&*host, &a).to_json();
        let ran = penta(
            &*host,
            &["tasks", "edit", &a, "--title", "X", "--blocked-by", &b],
        );
        assert_eq!(ran.code, 1, "{}", ran.err);
        assert_eq!(shown(&*host, &a).to_json(), before);
    }

    #[test]
    fn edit_refused_after_moving_a_subtask_puts_it_back_in_its_place() {
        let host = TempHost::new();
        let p = id_of(&created(&*host, &["tasks", "new", "P", "--json"]));
        let q = id_of(&created(&*host, &["tasks", "new", "Q", "--json"]));
        let sub = |title| {
            id_of(&created(
                &*host,
                &["tasks", "new", title, "--parent", &p, "--json"],
            ))
        };
        let order = [sub("S1"), sub("A"), sub("S2")];
        let ran = penta(
            &*host,
            &[
                "tasks",
                "edit",
                &order[1],
                "--parent",
                &q,
                "--blocked-by",
                &q,
            ],
        );
        assert_eq!(ran.code, 1, "{}", ran.err);
        assert_eq!(strings(&shown(&*host, &p), "subtasks"), order);
    }

    #[test]
    fn edit_json_changes_only_the_fields_present() {
        let host = TempHost::new();
        let a = id_of(&created(
            &*host,
            &[
                "tasks",
                "new",
                "A p2 @x 2030-05-06",
                "--description",
                "D",
                "--json",
            ],
        ));
        let after = created(&*host, &["tasks", "edit", &a, "--json", r#"{"title":"B"}"#]);
        assert_eq!(after.get("title").unwrap().as_str(), Some("B"));
        assert_eq!(after.get("priority").unwrap().as_u64(), Some(2));
        assert_eq!(after.get("description").unwrap().as_str(), Some("D"));
        assert_eq!(strings(&after, "tags"), ["x"]);
        assert_eq!(after.get("due").unwrap().as_str(), Some("2030-05-06"));

        let ran = penta_with(
            &*host,
            &["tasks", "edit", &a, "--json", "-"],
            r#"{"id":"A","due":null,"description":"","tags":["y"],"priority":1}"#
                .replace("\"A\"", &format!("\"{a}\""))
                .as_str(),
        );
        assert_eq!(ran.code, 0, "{}", ran.err);
        let after = shown(&*host, &a);
        assert!(matches!(after.get("due").unwrap(), json::Value::Null));
        assert_eq!(after.get("description").unwrap().as_str(), Some(""));
        assert_eq!(strings(&after, "tags"), ["y"]);
        assert_eq!(after.get("priority").unwrap().as_u64(), Some(1));
        assert_eq!(after.get("title").unwrap().as_str(), Some("B"));
    }

    #[test]
    fn markdown_round_trips_and_replaces_the_task() {
        let host = TempHost::new();
        let a = id_of(&created(
            &*host,
            &["tasks", "new", "A @x", "--description", "D", "--json"],
        ));
        let md = penta(&*host, &["tasks", "show", &a[..4], "--markdown"]);
        assert_eq!(md.code, 0);
        assert!(
            md.out.starts_with("---\n") && md.out.contains("title: A") && md.out.ends_with("D\n")
        );
        let file = host.tasks_folder().join(format!("{a}.md"));
        let bytes = std::fs::read(&file).unwrap();

        let ran = penta_with(&*host, &["tasks", "edit", &a, "--markdown", "-"], &md.out);
        assert_eq!(ran.code, 0, "{}", ran.err);
        assert_eq!(std::fs::read(&file).unwrap(), bytes, "written again");

        let changed = md.out.replace("title: A", "title: B").replace("D\n", "E\n");
        let ran = penta_with(&*host, &["tasks", "edit", &a, "--markdown", "-"], &changed);
        assert_eq!(ran.code, 0, "{}", ran.err);
        let after = shown(&*host, &a);
        assert_eq!(after.get("title").unwrap().as_str(), Some("B"));
        assert_eq!(after.get("description").unwrap().as_str(), Some("E"));
    }

    #[test]
    fn markdown_that_is_no_task_or_changes_the_id_is_refused() {
        let host = TempHost::new();
        let a = id_of(&created(&*host, &["tasks", "new", "A", "--json"]));
        let md = penta(&*host, &["tasks", "show", &a, "--markdown"]).out;
        let bytes = std::fs::read(host.tasks_folder().join(format!("{a}.md"))).unwrap();
        let other_id = md.replacen(&a, "0000000000ab", 1);
        for text in [
            "just words".to_owned(),
            "---\ntitle: x\n---\n".to_owned(),
            "---\nid: a\n  nested: b\n".to_owned(),
            other_id,
            md.replace("title: A", "title: "),
            md.replace("priority: 4", "priority: 9"),
            md.replace("---\n", "---\ntags:\n  - a b\n"),
            md.replace("---\n", "---\nparent: 0000\n"),
            String::new(),
        ] {
            let ran = penta_with(&*host, &["tasks", "edit", &a, "--markdown", "-"], &text);
            assert!(ran.code == 2 || ran.code == 1, "{text:?}");
            assert_eq!(
                std::fs::read(host.tasks_folder().join(format!("{a}.md"))).unwrap(),
                bytes,
                "{text:?}"
            );
        }
        assert_eq!(
            penta_with(
                &*host,
                &["tasks", "edit", &a, "--markdown", "-"],
                "just words"
            )
            .code,
            2
        );
        assert_eq!(
            penta(&*host, &["tasks", "show", &a, "--markdown", "--json"]).code,
            2
        );
    }

    /// The file of the Task `id`.
    fn file(host: &dyn Host, id: &str) -> std::path::PathBuf {
        host.tasks_folder().join(format!("{id}.md"))
    }

    #[test]
    fn edit_alone_saves_what_the_editor_made_of_a_copy() {
        let host = TempHost::editing("sed -i.bak -e 's/title: A/title: B/' -e 's/^D$/E/'");
        let a = id_of(&created(
            &*host,
            &["tasks", "new", "A", "--description", "D", "--json"],
        ));
        let ran = penta(&*host, &["tasks", "edit", &a[..4]]);
        assert_eq!((ran.code, ran.out), (0, format!("{a}\n")), "{}", ran.err);
        let after = shown(&*host, &a);
        assert_eq!(after.get("title").unwrap().as_str(), Some("B"));
        assert_eq!(after.get("description").unwrap().as_str(), Some("E"));
    }

    #[test]
    fn edit_alone_leaves_the_task_alone_when_the_text_is_unchanged() {
        let host = TempHost::editing("true");
        let a = id_of(&created(&*host, &["tasks", "new", "A", "--json"]));
        let bytes = std::fs::read(file(&*host, &a)).unwrap();
        assert_eq!(penta(&*host, &["tasks", "edit", &a]).code, 0);
        assert_eq!(std::fs::read(file(&*host, &a)).unwrap(), bytes);
    }

    #[test]
    fn edit_alone_refuses_invalid_text_and_a_failing_editor_keeping_the_task() {
        for (editor, code) in [
            ("echo just words >", 2),
            ("sed -i.bak 's/id: /id: 0/'", 2),
            ("false", 1),
        ] {
            let host = TempHost::editing(editor);
            let a = id_of(&created(&*host, &["tasks", "new", "A", "--json"]));
            let bytes = std::fs::read(file(&*host, &a)).unwrap();
            let ran = penta(&*host, &["tasks", "edit", &a]);
            assert_eq!(ran.code, code, "{editor}: {}", ran.err);
            assert_eq!(std::fs::read(file(&*host, &a)).unwrap(), bytes, "{editor}");
        }
    }

    #[test]
    fn edit_alone_without_an_editor_explains_markdown_from_stdin() {
        let host = TempHost::new();
        let a = id_of(&created(&*host, &["tasks", "new", "A", "--json"]));
        let ran = penta(&*host, &["tasks", "edit", &a]);
        assert_eq!(ran.code, 2);
        assert!(ran.err.contains("--markdown -"), "{}", ran.err);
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

    fn now() -> penta_tasks::Now {
        crate::clock::now()
    }

    /// Titles of the lines `list` printed, without their indentation.
    fn titles(ran: &Ran) -> Vec<String> {
        let tail = |l: &str| {
            let words: Vec<&str> = l.trim_start().split(' ').skip(1).collect();
            let at = words.iter().position(|w| !is_marker(w)).unwrap_or(0);
            words[at..]
                .iter()
                .take_while(|w| !w.starts_with('@'))
                .copied()
                .collect::<Vec<_>>()
                .join(" ")
        };
        ran.out.lines().map(tail).collect()
    }

    fn is_marker(word: &str) -> bool {
        (word.len() == 2 && word.starts_with('p'))
            || word.starts_with("20")
            || word.starts_with("19")
    }

    fn tagged(tasks: &Tasks, title: &str, priority: u8, tag: &str) -> penta_tasks::Task {
        tasks
            .create(NewTask {
                priority,
                tags: vec![tag.to_owned()],
                ..NewTask::titled(title)
            })
            .unwrap()
    }

    fn subtask(tasks: &Tasks, parent: &str, title: &str) -> penta_tasks::Task {
        tasks
            .create(NewTask {
                parent: Some(parent.to_owned()),
                ..NewTask::titled(title)
            })
            .unwrap()
    }

    #[test]
    fn list_filter_shows_the_filters_tasks_in_its_order() {
        let host = TempHost::new();
        let tasks = Tasks::open(host.tasks_folder()).unwrap();
        tagged(&tasks, "Low", 4, "work");
        tagged(&tasks, "High", 1, "work");
        tagged(&tasks, "Elsewhere", 1, "home");
        let filter = tasks.create_filter("Work", "@work", "", now()).unwrap();

        let manual = penta(&*host, &["tasks", "list", "--filter", "Work"]);
        assert_eq!(manual.code, 0, "{}", manual.err);
        assert_eq!(titles(&manual), ["Low", "High"]);

        let sort = penta_tasks::FilterSort::Priority(penta_tasks::Direction::Ascending);
        tasks.set_sort(&filter.id, sort, now()).unwrap();
        let sorted = penta(&*host, &["tasks", "list", "--filter", "Work", "--json"]);
        let ids: Vec<String> = parsed(&sorted.out)
            .as_array()
            .unwrap()
            .iter()
            .map(|t| t.get("title").unwrap().as_str().unwrap().to_owned())
            .collect();
        assert_eq!(ids, ["High", "Low"]);
    }

    #[test]
    fn list_query_matches_tags_wildcards_and_due() {
        let host = TempHost::new();
        let tasks = Tasks::open(host.tasks_folder()).unwrap();
        let overdue = tagged(&tasks, "Overdue", 4, "work");
        let due = penta_tasks::Due::parse("2000-01-01");
        tasks
            .edit(&overdue.id, "Overdue", "", 4, &["work".into()], due)
            .unwrap();
        tagged(&tasks, "Later", 4, "work");
        tagged(&tasks, "Plan", 4, "workshop");
        tagged(&tasks, "Home", 4, "home");

        let list = |q: &str| titles(&penta(&*host, &["tasks", "list", "--query", q]));
        assert_eq!(list("@work"), ["Overdue", "Later"]);
        assert_eq!(list("@work*"), ["Overdue", "Later", "Plan"]);
        assert_eq!(list("@work & due<=today"), ["Overdue"]);
    }

    #[test]
    fn list_filter_and_query_narrow_the_filter() {
        let host = TempHost::new();
        let tasks = Tasks::open(host.tasks_folder()).unwrap();
        tasks
            .create(NewTask {
                tags: vec!["work".into(), "urgent".into()],
                ..NewTask::titled("Both")
            })
            .unwrap();
        tagged(&tasks, "Work only", 4, "work");
        tagged(&tasks, "Urgent only", 4, "urgent");
        tasks.create_filter("Work", "@work", "", now()).unwrap();
        let ran = penta(
            &*host,
            &["tasks", "list", "--filter", "Work", "--query", "@urgent"],
        );
        assert_eq!(titles(&ran), ["Both"]);
    }

    #[test]
    fn list_refuses_an_unknown_filter_and_an_invalid_query() {
        let host = TempHost::new();
        let unknown = penta(&*host, &["tasks", "list", "--filter", "Nope"]);
        assert_eq!((unknown.code, unknown.out.as_str()), (1, ""));
        assert!(unknown.err.contains("Nope"), "{}", unknown.err);
        let invalid = penta(&*host, &["tasks", "list", "--query", "@a & & @b"]);
        assert_eq!((invalid.code, invalid.out.as_str()), (2, ""));
        assert!(
            invalid.err.starts_with("penta: invalid query: "),
            "{}",
            invalid.err
        );
        assert_eq!(penta(&*host, &["tasks", "list", "--query"]).code, 2);
    }

    #[test]
    fn list_indents_subtasks_under_their_parent() {
        let host = TempHost::new();
        let tasks = Tasks::open(host.tasks_folder()).unwrap();
        let parent = tasks.create(NewTask::titled("Parent")).unwrap();
        let other = tasks.create(NewTask::titled("Other")).unwrap();
        let first = subtask(&tasks, &parent.id, "First");
        let second = subtask(&tasks, &parent.id, "Second");
        let grand = subtask(&tasks, &first.id, "Grand");

        let list = penta(&*host, &["tasks", "list"]);
        let short = |t: &penta_tasks::Task| t.id[..4].to_owned();
        assert_eq!(
            list.out,
            format!(
                "{} Parent\n  {} First\n    {} Grand\n  {} Second\n{} Other\n",
                short(&parent),
                short(&first),
                short(&grand),
                short(&second),
                short(&other)
            )
        );

        let json = parsed(&penta(&*host, &["tasks", "list", "--json"]).out);
        let parent_json = json
            .as_array()
            .unwrap()
            .iter()
            .find(|t| t.get("id").unwrap().as_str() == Some(parent.id.as_str()))
            .unwrap();
        let subtasks: Vec<&str> = parent_json
            .get("subtasks")
            .unwrap()
            .as_array()
            .unwrap()
            .iter()
            .map(|s| s.as_str().unwrap())
            .collect();
        assert_eq!(subtasks, [first.id.as_str(), second.id.as_str()]);
    }

    #[test]
    fn list_shows_priority_due_and_tags() {
        let host = TempHost::new();
        let tasks = Tasks::open(host.tasks_folder()).unwrap();
        let task = tasks.create(NewTask::titled("Ship")).unwrap();
        let due = penta_tasks::Due::parse("2030-05-06");
        tasks
            .edit(&task.id, "Ship", "", 1, &["work".into(), "a".into()], due)
            .unwrap();
        assert_eq!(
            penta(&*host, &["tasks", "list"]).out,
            format!("{} p1 2030-05-06 Ship @work @a\n", &task.id[..4])
        );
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
        let sub = subtask(&tasks, &parent, "Child");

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

    const PNG: &[u8] = b"\x89PNG\r\n\x1a\n rest";

    /// A Task whose Description shows `references`, of which the files in
    /// `present` exist beside the Tasks. Its Item ID.
    fn task_showing(host: &TempHost, references: &[&str], present: &[&str]) -> String {
        let description = references
            .iter()
            .map(|r| format!("![]({r})"))
            .collect::<Vec<_>>()
            .join("\n\n");
        std::fs::create_dir_all(host.tasks_folder()).unwrap();
        for name in present {
            std::fs::write(host.tasks_folder().join(name), PNG).unwrap();
        }
        let args = ["tasks", "new", "T", "--description", &description, "--json"];
        id_of(&created(&**host, &args))
    }

    fn attachments(task: &json::Value) -> Vec<String> {
        strings(task, "attachments")
    }

    #[test]
    fn show_and_list_json_give_the_existing_attachments_as_absolute_paths_in_order() {
        let host = TempHost::new();
        let (b, a, gone) = ("bbbbbbbbbbbb.mp4", "aaaaaaaaaaaa.png", "cccccccccccc.png");
        let id = task_showing(&host, &[b, gone, a], &[a, b]);
        let plain = id_of(&created(&*host, &["tasks", "new", "Plain", "--json"]));
        let folder = std::path::absolute(host.tasks_folder()).unwrap();
        let expected: Vec<String> = [b, a]
            .map(|n| folder.join(n).to_str().unwrap().to_owned())
            .to_vec();

        assert_eq!(attachments(&shown(&*host, &id)), expected);
        assert!(attachments(&shown(&*host, &plain)).is_empty());
        let listed = created(&*host, &["tasks", "list", "--json"]);
        for task in listed.as_array().unwrap() {
            let want = if id_of(task) == id {
                &expected[..]
            } else {
                &[]
            };
            assert_eq!(attachments(task), want);
        }
    }

    #[test]
    fn show_text_lists_the_attachments_under_the_description() {
        let host = TempHost::new();
        let name = "aaaaaaaaaaaa.png";
        let id = task_showing(&host, &[name, "cccccccccccc.png"], &[name]);
        let path = std::path::absolute(host.tasks_folder().join(name)).unwrap();
        let text = penta(&*host, &["tasks", "show", &id]).out;
        assert!(
            text.ends_with(&format!(
                "{}\n\n{}\n",
                "![](aaaaaaaaaaaa.png)\n\n![](cccccccccccc.png)",
                path.display()
            )),
            "{text}"
        );
    }

    #[test]
    fn show_markdown_stays_byte_exact_with_attachments() {
        let host = TempHost::new();
        let id = task_showing(&host, &["aaaaaaaaaaaa.png"], &["aaaaaaaaaaaa.png"]);
        let md = penta(&*host, &["tasks", "show", &id, "--markdown"]).out;
        assert!(
            md.contains("![](aaaaaaaaaaaa.png)") && !md.contains(&host.1.display().to_string())
        );
    }

    #[test]
    fn an_attachment_goes_once_no_description_shows_it() {
        let host = TempHost::new();
        let (a, b) = ("aaaaaaaaaaaa.png", "bbbbbbbbbbbb.png");
        let id = task_showing(&host, &[a, b], &[a, b]);
        let other = task_showing(&host, &[b], &[]);
        let exists = |name| host.tasks_folder().join(name).exists();

        let edited = penta(&*host, &["tasks", "edit", &id, "--description", "text"]);
        assert_eq!(edited.code, 0);
        assert!(!exists(a), "no Task shows it any more");
        assert!(exists(b), "another Task still shows it");

        assert_eq!(penta(&*host, &["tasks", "done", &other]).code, 0);
        assert!(!exists(b));
    }

    #[test]
    fn attachments_are_output_only() {
        let host = TempHost::new();
        let schema = parsed(&penta(&*host, &["tasks", "schema"]).out);
        let field = schema
            .get("properties")
            .unwrap()
            .get("attachments")
            .unwrap();
        assert!(
            field
                .get("description")
                .unwrap()
                .as_str()
                .unwrap()
                .contains("output only")
        );
        assert!(
            schema
                .get("required")
                .unwrap()
                .as_array()
                .unwrap()
                .iter()
                .all(|r| r.as_str() != Some("attachments"))
        );

        let id = id_of(&created(&*host, &["tasks", "new", "A", "--json"]));
        let object = r#"{"title":"X","attachments":[]}"#;
        assert_eq!(penta(&*host, &["tasks", "new", "--json", object]).code, 2);
        assert_eq!(
            penta(&*host, &["tasks", "edit", &id, "--json", object]).code,
            2
        );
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
            .create(NewTask {
                priority: 1,
                tags: vec!["x".into()],
                parent: Some(id.clone()),
                ..NewTask::titled("B")
            })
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
        let ran = penta(&*host, &["tasks", "new", "A", "--parent", "0000"]);
        assert_eq!((ran.code, ran.out.as_str()), (1, ""));
        assert!(ran.err.starts_with("penta: "), "{}", ran.err);
    }

    #[test]
    fn a_failure_with_json_prints_the_error_on_stdout() {
        let host = TempHost::new();
        let ran = penta(&*host, &["tasks", "new", "A", "--parent", "0000", "--json"]);
        assert_eq!((ran.code, ran.err.as_str()), (1, ""));
        assert!(parsed(&ran.out).get("error").unwrap().as_str().is_some());
    }

    fn file_count(host: &dyn Host) -> usize {
        std::fs::read_dir(host.tasks_folder())
            .map(|d| d.filter(|e| e.as_ref().unwrap().path().is_file()).count())
            .unwrap_or(0)
    }

    #[test]
    fn done_and_reject_delete_the_task_and_its_subtasks_and_print_them() {
        for (command, json) in [("done", false), ("reject", true)] {
            let host = TempHost::new();
            let a = id_of(&created(&*host, &["tasks", "new", "A", "--json"]));
            let b = id_of(&created(
                &*host,
                &["tasks", "new", "B", "--parent", &a, "--json"],
            ));
            let c = id_of(&created(&*host, &["tasks", "new", "C", "--json"]));
            let d = id_of(&created(
                &*host,
                &["tasks", "new", "D", "--blocked-by", &a, "--json"],
            ));
            assert_eq!(file_count(&*host), 4);

            let mut args = vec!["tasks", command, &a[..4]];
            args.extend(json.then_some("--json"));
            let ran = penta(&*host, &args);
            assert_eq!(ran.code, 0, "{}", ran.err);
            if json {
                let closed = parsed(&ran.out);
                let ids: Vec<&str> = (closed.as_array().unwrap().iter())
                    .map(|t| t.get("id").unwrap().as_str().unwrap())
                    .collect();
                assert_eq!(ids, [a.as_str(), b.as_str()]);
            } else {
                assert_eq!(ran.out.lines().count(), 2, "{}", ran.out);
                assert!(ran.out.contains(" A") && ran.out.contains(" B"));
            }
            assert_eq!(file_count(&*host), 2);
            let list = penta(&*host, &["tasks", "list", "--json"]);
            let open = parsed(&list.out);
            assert_eq!(open.as_array().unwrap().len(), 2);
            let blocked = created(&*host, &["tasks", "show", &d, "--json"]);
            assert!(strings(&blocked, "blocked-by").is_empty());
            assert!(penta(&*host, &["tasks", "show", &c]).code == 0);
        }
    }

    #[test]
    fn done_with_an_unknown_or_ambiguous_id_changes_nothing() {
        let host = TempHost::new();
        created(&*host, &["tasks", "new", "A", "--json"]);
        for id in ["aaaaaaaaaaaa", "aaaabbbbbbbb"] {
            let task = format!("---\nid: {id}\ntitle: T\npriority: 4\n---\n");
            std::fs::write(file(&*host, id), task).unwrap();
        }
        let ambiguous = penta(&*host, &["tasks", "done", "aaaa"]);
        assert_eq!(ambiguous.code, 2, "{}", ambiguous.err);
        assert!(ambiguous.err.contains("aaaabbbbbbbb"), "{}", ambiguous.err);
        let unknown = penta(&*host, &["tasks", "done", "zzzzzz"]);
        assert_eq!(unknown.code, 1);
        let short = penta(&*host, &["tasks", "reject", "ab"]);
        assert_eq!(short.code, 2);
        let none = penta(&*host, &["tasks", "done"]);
        assert_eq!(none.code, 2);
        assert_eq!(file_count(&*host), 3);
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
            &["tasks", "new", "a", "--query", "@x"],
            &["tasks", "schema", "--filter", "Work"],
            &["tasks", "new", "   "],
            &["tasks", "new", "p1 @a today"],
            &["tasks", "new", "A", "--priority", "5"],
            &["tasks", "new", "A", "--due", "tomorrow"],
            &["tasks", "new", "A", "--tag"],
        ] {
            let ran = penta(&*host, args);
            assert_eq!((ran.code, ran.out.as_str()), (2, ""), "{args:?}");
            assert!(ran.err.starts_with("penta: "), "{args:?}: {}", ran.err);
        }
        let json = penta(&*host, &["tasks", "new", "--json"]);
        assert_eq!(json.code, 2);
        assert!(parsed(&json.out).get("error").is_some());
    }

    #[test]
    fn changing_commands_without_a_connection_do_not_try_to_sync() {
        let host = TempHost::new();
        let new = penta(&*host, &["tasks", "new", "A"]);
        assert_eq!((new.code, new.err.as_str()), (0, ""));
        assert!(!host.sync_state_folder().exists());
    }
}
