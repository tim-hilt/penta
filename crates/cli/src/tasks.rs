//! `penta tasks …`.

use std::io;

use penta_base::json::{self, Value};
use penta_tasks::{Task, Tasks};

use crate::{Args, Failure, Host};

const HELP: &str = "\
Usage: penta tasks <command> [--json]

Commands:
  new \"<Title>\"   Create a Task and print its Item ID (--json: the Task)
  list            List the Open Tasks, oldest first (--json: an array of Tasks)
";

const HELP_NEW: &str = "\
Usage: penta tasks new \"<Title>\" [--json]

Creates a Task with that Title and prints its Item ID.
With --json, prints the Task object.
";

const HELP_LIST: &str = "\
Usage: penta tasks list [--json]

Prints one line per Open Task, oldest first: Item ID, Priority (not for P4),
Due date, Title, Tags. With --json, prints an array of Task objects.
";

pub(crate) fn help(words: &[&str]) -> Result<String, Failure> {
    match words {
        [] => Ok(HELP),
        ["new"] => Ok(HELP_NEW),
        ["list"] => Ok(HELP_LIST),
        [other, ..] => return Err(unknown(other)),
    }
    .map(str::to_owned)
}

/// Runs `words` (after `tasks`) against the Host's Tasks.
pub(crate) fn run(words: &[&str], args: &Args, host: &dyn Host) -> Result<String, Failure> {
    let json = args.has("--json");
    match words {
        ["new", title] => {
            let task = open(host)?.create(title, 4, &[], None)?;
            Ok(if json {
                line(task_json(&task))
            } else {
                format!("{}\n", task.id)
            })
        }
        ["new"] => Err(Failure::Usage("new needs a Title".into())),
        ["new", ..] => Err(Failure::Usage("new takes one Title; quote it".into())),
        ["list"] => {
            let tasks: Vec<Task> = (open(host)?.rows()?.into_iter()).map(|r| r.task).collect();
            Ok(if json {
                line(Value::Array(tasks.iter().map(task_json).collect()))
            } else {
                tasks
                    .iter()
                    .map(|t| format!("{}\n", task_line(t)))
                    .collect()
            })
        }
        ["list", ..] => Err(Failure::Usage("list takes no arguments".into())),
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
fn task_line(task: &Task) -> String {
    let mut parts = vec![task.id.clone()];
    if task.priority < 4 {
        parts.push(format!("p{}", task.priority));
    }
    parts.extend(task.due.map(|due| due.to_string()));
    parts.push(task.title.clone());
    parts.extend(task.tags.iter().map(|tag| format!("@{tag}")));
    parts.join(" ")
}

/// The Task object, with the Task file's field names.
fn task_json(task: &Task) -> Value {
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
    ])
}
