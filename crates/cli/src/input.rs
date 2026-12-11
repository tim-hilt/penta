//! Reading what a command line says: text from stdin or inline, the values of
//! the field flags `new` and `edit` share, and the Task object `--json` takes.

use std::io::Read;

use penta_base::json::{self, Value};
use penta_tasks::{Due, Error};

use crate::Failure;

pub(crate) fn usage(message: impl Into<String>) -> Failure {
    Failure::Usage(message.into())
}

/// The text a flag reads: stdin for `-`, else `source` itself.
pub(crate) fn read(source: &str, stdin: &mut dyn Read) -> Result<String, Failure> {
    if source != "-" {
        return Ok(source.to_owned());
    }
    let mut text = String::new();
    stdin.read_to_string(&mut text)?;
    Ok(text)
}

/// `--priority`: 1 to 4.
pub(crate) fn priority(text: &str) -> Result<u8, Failure> {
    text.parse::<u8>()
        .ok()
        .filter(|p| (1..=4).contains(p))
        .ok_or_else(|| usage(format!("--priority takes 1 to 4, not {text}")))
}

/// `--due`: `YYYY-MM-DD` with an optional `THH:MM+HH:MM`.
pub(crate) fn due(text: &str) -> Result<Due, Failure> {
    Due::parse(text)
        .ok_or_else(|| usage(format!("--due takes YYYY-MM-DD[THH:MM+HH:MM], not {text}")))
}

/// The fields a Task object gives; `None` for those it leaves out, and
/// `Some(None)` for a `due` or `parent` that is `null`. Parent and Blockers
/// are Item ID prefixes, as typed.
#[derive(Default)]
pub(crate) struct Fields {
    pub title: Option<String>,
    pub description: Option<String>,
    pub priority: Option<u8>,
    pub tags: Option<Vec<String>>,
    pub due: Option<Option<Due>>,
    pub parent: Option<Option<String>>,
    pub blocked_by: Option<Vec<String>>,
}

/// The Task object (see `tasks schema`) in `text`, any subset of its fields.
/// An `id` is taken only if it is `own_id`; `subtasks`, `attachments`, unknown fields and
/// wrong types are usage errors.
pub(crate) fn task_object(text: &str, own_id: Option<&str>) -> Result<Fields, Failure> {
    let value = json::parse(text).map_err(|e| usage(format!("--json: {e}")))?;
    let object = (value.as_object()).ok_or_else(|| usage("--json takes a Task object"))?;
    let mut fields = Fields::default();
    for (key, v) in object.iter() {
        let wrong = || usage(format!("--json: {key} has the wrong type"));
        let text = || v.as_str().map(str::to_owned).ok_or_else(wrong);
        let nullable = || match v {
            Value::Null => Ok(None),
            _ => text().map(Some),
        };
        match key {
            "id" if own_id.is_some() && v.as_str() == own_id => {}
            "id" if own_id.is_some() => return Err(usage(Error::IdChanged.to_string())),
            "title" => fields.title = Some(text()?),
            "description" => fields.description = Some(text()?),
            "priority" => {
                let p = v.as_u64().filter(|p| (1..=4).contains(p));
                fields.priority = Some(p.ok_or_else(wrong)? as u8);
            }
            "tags" => fields.tags = Some(strings(v).ok_or_else(wrong)?),
            "due" => {
                let due = nullable()?.map(|d| Due::parse(&d).ok_or_else(wrong));
                fields.due = Some(due.transpose()?);
            }
            "parent" => fields.parent = Some(nullable()?),
            "blocked-by" => fields.blocked_by = Some(strings(v).ok_or_else(wrong)?),
            _ => return Err(usage(format!("--json: unknown field {key}"))),
        }
    }
    Ok(fields)
}

/// The strings of a JSON array; `None` if it is anything else.
fn strings(value: &Value) -> Option<Vec<String>> {
    (value.as_array()?.iter())
        .map(|v| v.as_str().map(str::to_owned))
        .collect()
}
