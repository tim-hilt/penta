//! `penta tasks …`.

use std::io::{self, Read};
use std::path::{self, Path, PathBuf};

use penta_base::attachments::is_attachment_file;
use penta_base::json::{self, Value};
use penta_base::markdown::attachment_targets;
use penta_tasks::{Task, Tasks};

use crate::ids::Index;
use crate::{Args, Failure, Host, edit_task, listing, new_task, schema};

const HELP: &str = "\
Usage: penta tasks <command> [--json]

Commands:
  new \"<Title>\"   Create a Task and print its Item ID (--json: the Task)
  list            List the Open Tasks (--filter, --query; --json: an array of Tasks)
  show <id>       Print a whole Task (--json: the Task; --markdown: its file)
  edit <id>       Change a Task by field flags, --json <patch|-> or --markdown -
  done <id>       Close a Task as Done, with its Open Subtasks
  reject <id>     Close a Task as Rejected, with its Open Subtasks
  schema          Print the JSON Schema of the Task object

An <id> is a prefix of at least 4 characters of an Item ID.
";

const HELP_NEW: &str = "\
Usage: penta tasks new \"<Title>\" [options]
       penta tasks new --json <object|->

Creates a Task and prints its Item ID. The Title reads Quick Add Shortcuts:
`p1`, `@tag`, `today`, `tom`, `mon`, `2025-06-03`, `14:00`. A flag overrides
what Shortcuts set.

Options:
  --description <text>   The Description
  --priority 1-4         The Priority
  --tag <tag>            A Tag; repeatable; replaces the Shortcuts' Tags
  --due <date>           YYYY-MM-DD or YYYY-MM-DDTHH:MM+HH:MM
  --parent <id>          Make it that Task's last Subtask
  --blocked-by <id>      A Blocker; repeatable
  --json                 Print the Task; with an object (or - for stdin), create
                         from the Task object without `id` instead: only `title`
                         is needed, and Shortcuts are not read

<id> is an Item ID prefix of an Open Task.
";

const HELP_LIST: &str = "\
Usage: penta tasks list [options]

Prints one line per Open Task, oldest first: the shortest unique prefix of the
Item ID (at least 4 characters), Priority (not for P4), Due date, Title, Tags.
Subtasks are indented under their Parent.

Options:
  --filter <title>   List what the Filter with that Title shows, in its order
  --query <q>        List the Tasks a Query matches; with --filter, those of
                     the Filter that it matches too
  --json             Print an array of Task objects
";

const HELP_SHOW: &str = "\
Usage: penta tasks show <id> [options]

Prints the Title, Priority, Due date, Tags, Parent, Blockers, Subtasks and
Description of the Task. <id> is a prefix of at least 4 characters of its
Item ID.

Options:
  --json       Print the Task object
  --markdown   Print the Task's file
";

const HELP_EDIT: &str = "\
Usage: penta tasks edit <id> [options]
       penta tasks edit <id> --json <patch|->
       penta tasks edit <id> --markdown -
       penta tasks edit <id>

Changes the fields given and nothing else, and prints the Item ID.
A change that is refused leaves the Task as it was.

Options:
  --title <text>           The Title
  --description <text>     The Description
  --priority 1-4           The Priority
  --due <date>|none        The Due date; none clears it
  --add-tag <tag>          Add a Tag; repeatable
  --remove-tag <tag>       Remove a Tag; repeatable
  --parent <id>|none       The Parent; none makes the Task top-level
  --blocked-by <id>|none   Replace the Blockers; repeatable; none clears them
  --json [<patch|->]       Print the Task, not the Item ID; given a partial Task
                           object, only its fields change: null clears due and
                           parent, tags replaces the Tags, an id must be the
                           Task's own
  --markdown -             Replace the Task by the Markdown on stdin, as
                           `show <id> --markdown` prints it

Without flags, opens the Task's Markdown in $VISUAL or $EDITOR (in a terminal
only) and saves it on quit; unchanged text changes nothing.
";

const HELP_CLOSE: &str = "\
Usage: penta tasks done <id> [options]
       penta tasks reject <id> [options]

Closes the Task as Done or Rejected, with its Open Subtasks, at once: their
files are Deleted and there is no Revert. Prints every Task it Closed.
A Task Blocked by a Closed one is no longer Blocked.

Options:
  --json   Print an array of the Closed Tasks
";

const HELP_SCHEMA: &str = "\
Usage: penta tasks schema

Prints the JSON Schema (draft 2020-12) of the Task object.
";

pub(crate) fn help(words: &[&str]) -> Result<String, Failure> {
    match words {
        [] => Ok(HELP),
        ["new"] => Ok(HELP_NEW),
        ["list"] => Ok(HELP_LIST),
        ["show"] => Ok(HELP_SHOW),
        ["edit"] => Ok(HELP_EDIT),
        ["done" | "reject"] => Ok(HELP_CLOSE),
        ["schema"] => Ok(HELP_SCHEMA),
        [other, ..] => return Err(unknown(other)),
    }
    .map(str::to_owned)
}

/// Runs `words` (after `tasks`) against the Host's Tasks.
pub(crate) fn run(
    words: &[&str],
    args: &Args,
    stdin: &mut dyn Read,
    host: &dyn Host,
) -> Result<String, Failure> {
    let json = args.has("--json");
    args.only_flags(match words {
        ["list", ..] => &["--filter", "--query"],
        ["show", ..] => &["--markdown"],
        ["edit", ..] => edit_task::FLAGS,
        ["new", ..] => new_task::FLAGS,
        _ => &[],
    })?;
    match words {
        ["new", rest @ ..] => {
            let tasks = open(host)?;
            let id = new_task::create(rest, args, stdin, &tasks)?;
            changed(&tasks, &id, json, &absolute_folder(host))
        }
        ["edit", rest @ ..] => {
            let tasks = open(host)?;
            let id = edit_task::edit(rest, args, stdin, host.editor(), &tasks)?;
            changed(&tasks, &id, json, &absolute_folder(host))
        }
        ["done" | "reject", rest @ ..] => close(rest, json, host),
        ["list"] => {
            let (filter, query) = (args.value("--filter")?, args.value("--query")?);
            let tasks = open(host)?;
            let folder = absolute_folder(host);
            let index = Index::new(tasks.rows()?);
            let rows = listing::select(&tasks, filter, query)?;
            Ok(if json {
                line(Value::Array(
                    rows.iter()
                        .map(|r| task_json(&r.task, &index, &folder))
                        .collect(),
                ))
            } else {
                listing::text(&rows, &index)
            })
        }
        ["list", ..] => Err(Failure::Usage("list takes no arguments".into())),
        ["show", prefix] => {
            let tasks = open(host)?;
            let folder = absolute_folder(host);
            let index = Index::new(tasks.rows()?);
            let task = &index.resolve(prefix)?.task;
            if args.has("--markdown") {
                if json {
                    return Err(Failure::Usage(
                        "--markdown and --json exclude each other".into(),
                    ));
                }
                return Ok(tasks.markdown(&task.id)?);
            }
            Ok(if json {
                line(task_json(task, &index, &folder))
            } else {
                task_text(task, &index, &folder)
            })
        }
        ["show"] => Err(Failure::Usage("show needs an <id>".into())),
        ["show", ..] => Err(Failure::Usage("show takes one <id>".into())),
        ["schema"] => Ok(schema::TASK.to_owned()),
        ["schema", ..] => Err(Failure::Usage("schema takes no arguments".into())),
        [] => Err(Failure::Usage("tasks needs a command; see --help".into())),
        [other, ..] => Err(unknown(other)),
    }
}

/// What a command that changed the Task `id` prints: its Item ID, or with
/// `json` the Task, read back, since a Task a change returns lacks its Blockers.
fn changed(tasks: &Tasks, id: &str, json: bool, folder: &Path) -> Result<String, Failure> {
    if !json {
        return Ok(format!("{id}\n"));
    }
    let index = Index::new(tasks.rows()?);
    Ok(line(task_json(&index.resolve(id)?.task, &index, folder)))
}

/// Closes the Task the one prefix in `words` names, with its Open Subtasks,
/// and prints what it Closed: the Task, then its Subtasks. Done and Rejected
/// alike Delete the files (ADR-0026); the CLI has no Revert window, so the
/// Close is committed at once.
fn close(words: &[&str], json: bool, host: &dyn Host) -> Result<String, Failure> {
    let [prefix] = words else {
        return Err(Failure::Usage("done and reject take one <id>".into()));
    };
    let tasks = open(host)?;
    let folder = absolute_folder(host);
    let index = Index::new(tasks.rows()?);
    let root = index.resolve(prefix)?;
    let mut closed = vec![root];
    let mut next = 0;
    while let Some(row) = closed.get(next) {
        next += 1;
        let subtasks = index.subtasks(&row.task.id);
        closed.extend(subtasks);
    }
    let out = if json {
        line(Value::Array(
            closed
                .iter()
                .map(|r| task_json(&r.task, &index, &folder))
                .collect(),
        ))
    } else {
        closed
            .iter()
            .map(|r| task_line(&r.task, &index) + "\n")
            .collect()
    };
    tasks.close(&root.task.id)?;
    tasks.commit()?;
    Ok(out)
}

fn unknown(command: &str) -> Failure {
    Failure::Usage(format!("unknown tasks command {command}"))
}

fn open(host: &dyn Host) -> io::Result<Tasks> {
    Tasks::open(host.tasks_folder())
}

fn line(value: Value) -> String {
    format!("{}\n", value.to_json())
}

/// `<id> [p1] [due] <title> [@tag…]`
pub(crate) fn task_line(task: &Task, index: &Index) -> String {
    let mut parts = vec![index.shortest(&task.id).to_owned()];
    if task.priority < 4 {
        parts.push(format!("p{}", task.priority));
    }
    parts.extend(task.due.map(|due| due.to_string()));
    parts.push(task.title.clone());
    parts.extend(task.tags.iter().map(|tag| format!("@{tag}")));
    parts.join(" ")
}

/// A Task as `show` prints it: the fields it has, then the Description.
fn task_text(task: &Task, index: &Index, folder: &Path) -> String {
    let reference = |id: &str, title: &str| format!("{} {title}", index.shortest(id));
    let mut out = format!(
        "{}\nPriority: p{}\n",
        reference(&task.id, &task.title),
        task.priority
    );
    let mut field = |name: &str, value: String| {
        if !value.is_empty() {
            out.push_str(&format!("{name}: {value}\n"));
        }
    };
    field("Due", task.due.map(|d| d.to_string()).unwrap_or_default());
    field(
        "Tags",
        task.tags
            .iter()
            .map(|t| format!("@{t}"))
            .collect::<Vec<_>>()
            .join(" "),
    );
    let parent = (task.parent.as_deref())
        .and_then(|id| Some(reference(id, index.title_of(id)?)))
        .unwrap_or_default();
    field("Parent", parent);
    let list = |refs: Vec<String>| refs.join("; ");
    field(
        "Blocked by",
        list(
            task.blocked_by
                .iter()
                .map(|b| reference(&b.id, &b.title))
                .collect(),
        ),
    );
    field(
        "Subtasks",
        list(
            index
                .subtasks(&task.id)
                .iter()
                .map(|r| reference(&r.task.id, &r.task.title))
                .collect(),
        ),
    );
    if !task.description.is_empty() {
        out.push_str(&format!("\n{}\n", task.description.trim_end()));
    }
    let paths = attachment_paths(task, folder);
    if !paths.is_empty() {
        out.push('\n');
        for path in paths {
            out.push_str(&format!("{}\n", path.display()));
        }
    }
    out
}

/// The Task object, with the Task file's field names.
fn task_json(task: &Task, index: &Index, folder: &Path) -> Value {
    let text = |s: &Option<String>| s.as_deref().map_or(Value::Null, json::string);
    json::object([
        ("id", json::string(&task.id)),
        ("title", json::string(&task.title)),
        ("description", json::string(&task.description)),
        ("priority", json::number(task.priority)),
        (
            "tags",
            Value::Array(task.tags.iter().map(|t| json::string(t)).collect()),
        ),
        ("due", text(&task.due.map(|d| d.to_string()))),
        ("parent", text(&task.parent)),
        (
            "blocked-by",
            Value::Array(
                task.blocked_by
                    .iter()
                    .map(|b| json::string(&b.id))
                    .collect(),
            ),
        ),
        (
            "subtasks",
            Value::Array(
                (index.subtasks(&task.id).iter())
                    .map(|r| json::string(&r.task.id))
                    .collect(),
            ),
        ),
        (
            "attachments",
            Value::Array(
                (attachment_paths(task, folder).iter())
                    .map(|p| json::string(&p.to_string_lossy()))
                    .collect(),
            ),
        ),
    ])
}

/// The folder of the Tasks, absolute, so that paths into it work from anywhere.
fn absolute_folder(host: &dyn Host) -> PathBuf {
    let folder = host.tasks_folder();
    path::absolute(&folder).unwrap_or(folder)
}

/// The files the Description shows that exist on this Device, in order.
fn attachment_paths(task: &Task, folder: &Path) -> Vec<PathBuf> {
    attachment_targets(&task.description)
        .into_iter()
        .filter(|reference| is_attachment_file(reference))
        .map(|reference| folder.join(reference))
        .filter(|path| path.is_file())
        .collect()
}
