//! `penta tasks …`.

use std::io::{self, Read};

use penta_base::json::{self, Value};
use penta_tasks::{Task, Tasks};

use crate::ids::Index;
use crate::{Args, Failure, Host, listing, new_task, schema};

const HELP: &str = "\
Usage: penta tasks <command> [--json]

Commands:
  new \"<Title>\"   Create a Task and print its Item ID (--json: the Task)
  list            List the Open Tasks (--filter, --query; --json: an array of Tasks)
  show <id>       Print a whole Task (--json: the Task)
  schema          Print the JSON Schema of the Task object

An <id> is a prefix of at least 4 characters of an Item ID.
";

const HELP_NEW: &str = "\
Usage: penta tasks new \"<Title>\" [--description <text>] [--priority 1-4]
                       [--tag <tag>]... [--due <date>] [--parent <id>]
                       [--blocked-by <id>]... [--json]
       penta tasks new --json <object|->

Creates a Task and prints its Item ID. The Title reads Quick Add Shortcuts:
`p1`, `@tag`, `today`, `tom`, `mon`, `2025-06-03`, `14:00`. A flag overrides
what Shortcuts set; --tag replaces their Tags. --due is YYYY-MM-DD or
YYYY-MM-DDTHH:MM+HH:MM. --parent makes it that Task's last Subtask.
<id> is an Item ID prefix of an Open Task.
--json with an object (or - for stdin) creates from the Task object without
`id`; only `title` is needed, and Shortcuts are not read. Alone, --json prints
the Task object.
";

const HELP_LIST: &str = "\
Usage: penta tasks list [--filter <title>] [--query <q>] [--json]

Prints one line per Open Task, oldest first: the shortest unique prefix of the
Item ID (at least 4 characters), Priority (not for P4), Due date, Title, Tags.
Subtasks are indented under their Parent.
--filter lists what the Filter with that Title shows, in its order.
--query lists the Tasks a Query matches; with --filter, those of the Filter
that it matches too.
With --json, prints an array of Task objects.
";

const HELP_SHOW: &str = "\
Usage: penta tasks show <id> [--json]

Prints the Title, Priority, Due date, Tags, Parent, Blockers, Subtasks and
Description of the Task. <id> is a prefix of at least 4 characters of its
Item ID. With --json, prints the Task object.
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
        ["new", ..] => new_task::FLAGS,
        _ => &[],
    })?;
    match words {
        ["new", rest @ ..] => {
            let tasks = open(host)?;
            let id = new_task::create(rest, args, stdin, &tasks)?;
            Ok(if json {
                // Read back: a Task a change returns lacks its Blockers.
                let index = Index::new(tasks.rows()?);
                line(task_json(&index.resolve(&id)?.task, &index))
            } else {
                format!("{id}\n")
            })
        }
        ["list"] => {
            let (filter, query) = (args.value("--filter")?, args.value("--query")?);
            let tasks = open(host)?;
            let index = Index::new(tasks.rows()?);
            let rows = listing::select(&tasks, filter, query)?;
            Ok(if json {
                line(Value::Array(
                    rows.iter().map(|r| task_json(&r.task, &index)).collect(),
                ))
            } else {
                listing::text(&rows, &index)
            })
        }
        ["list", ..] => Err(Failure::Usage("list takes no arguments".into())),
        ["show", prefix] => {
            let index = Index::new(open(host)?.rows()?);
            let task = &index.resolve(prefix)?.task;
            Ok(if json {
                line(task_json(task, &index))
            } else {
                task_text(task, &index)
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
fn task_text(task: &Task, index: &Index) -> String {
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
    out
}

/// The Task object, with the Task file's field names.
fn task_json(task: &Task, index: &Index) -> Value {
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
    ])
}
