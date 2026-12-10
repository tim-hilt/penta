//! `penta tasks new`: a Task from a Title with Quick Add Shortcuts and flags,
//! or from a Task object (`--json`).

use std::io::Read;

use penta_base::json::{self, Value};
use penta_base::tag;
use penta_tasks::{Due, QuickAdd, Tasks};

use crate::ids::Index;
use crate::{Args, Failure, clock};

/// The flags that set a field, which `--json` replaces.
pub(crate) const FLAGS: &[&str] = &[
    "--description",
    "--priority",
    "--tag",
    "--due",
    "--parent",
    "--blocked-by",
];

fn usage(message: impl Into<String>) -> Failure {
    Failure::Usage(message.into())
}

/// What to create. Parent and Blockers are Item ID prefixes, as typed.
struct Draft {
    title: String,
    description: String,
    priority: u8,
    tags: Vec<String>,
    due: Option<Due>,
    parent: Option<String>,
    blocked_by: Vec<String>,
}

/// Creates the Task the command line describes, all or nothing, and returns
/// its Item ID. A usage error leaves the Tasks untouched; so does any failure.
pub(crate) fn create(
    words: &[&str],
    args: &Args,
    stdin: &mut dyn Read,
    tasks: &Tasks,
) -> Result<String, Failure> {
    let draft = match args.json_input() {
        Some(source) => {
            if !words.is_empty() || FLAGS.iter().any(|f| args.has(f)) {
                return Err(usage("--json replaces the Title and the field flags"));
            }
            Draft::from_json(&read(source, stdin)?)?
        }
        None => Draft::from_words(words, args)?,
    };
    draft.checked()?.save(tasks)
}

fn read(source: &str, stdin: &mut dyn Read) -> Result<String, Failure> {
    if source != "-" {
        return Ok(source.to_owned());
    }
    let mut text = String::new();
    stdin.read_to_string(&mut text)?;
    Ok(text)
}

impl Draft {
    /// The Title goes through Quick Add; a flag overrides what its Shortcuts set.
    fn from_words(words: &[&str], args: &Args) -> Result<Self, Failure> {
        let [title] = words else {
            return Err(usage(if words.is_empty() {
                "new needs a Title"
            } else {
                "new takes one Title; quote it"
            }));
        };
        let mut quick = QuickAdd::new();
        quick.replace(0, u32::MAX, title);
        let now = clock::now();
        let priority = match args.value("--priority")? {
            Some(p) => p
                .parse::<u8>()
                .ok()
                .filter(|p| (1..=4).contains(p))
                .ok_or_else(|| usage(format!("--priority takes 1 to 4, not {p}")))?,
            None => quick.priority().unwrap_or(4),
        };
        let due =
            match args.value("--due")? {
                Some(d) => Some(Due::parse(d).ok_or_else(|| {
                    usage(format!("--due takes YYYY-MM-DD[THH:MM+HH:MM], not {d}"))
                })?),
                None => quick.due(now),
            };
        let flagged: Vec<String> = (args.values("--tag")?.into_iter())
            .map(str::to_owned)
            .collect();
        Ok(Self {
            title: quick.title(),
            description: args.value("--description")?.unwrap_or_default().to_owned(),
            priority,
            tags: if flagged.is_empty() {
                quick.tags()
            } else {
                flagged
            },
            due,
            parent: args.value("--parent")?.map(str::to_owned),
            blocked_by: (args.values("--blocked-by")?.into_iter())
                .map(str::to_owned)
                .collect(),
        })
    }

    /// The Task object without `id` (and `subtasks`); only `title` is needed.
    fn from_json(text: &str) -> Result<Self, Failure> {
        let value = json::parse(text).map_err(|e| usage(format!("--json: {e}")))?;
        let object = (value.as_object()).ok_or_else(|| usage("--json takes a Task object"))?;
        let mut draft = Self {
            title: String::new(),
            description: String::new(),
            priority: 4,
            tags: Vec::new(),
            due: None,
            parent: None,
            blocked_by: Vec::new(),
        };
        for (key, v) in object.iter() {
            let wrong = || usage(format!("--json: {key} has the wrong type"));
            match key {
                "title" => draft.title = v.as_str().ok_or_else(wrong)?.to_owned(),
                "description" => draft.description = v.as_str().ok_or_else(wrong)?.to_owned(),
                "priority" => {
                    let p = v
                        .as_u64()
                        .filter(|p| (1..=4).contains(p))
                        .ok_or_else(wrong)?;
                    draft.priority = p as u8;
                }
                "tags" => draft.tags = strings(v).ok_or_else(wrong)?,
                "due" => {
                    draft.due = match v {
                        Value::Null => None,
                        _ => Some(Due::parse(v.as_str().ok_or_else(wrong)?).ok_or_else(wrong)?),
                    }
                }
                "parent" => {
                    draft.parent = match v {
                        Value::Null => None,
                        _ => Some(v.as_str().ok_or_else(wrong)?.to_owned()),
                    }
                }
                "blocked-by" => draft.blocked_by = strings(v).ok_or_else(wrong)?,
                _ => return Err(usage(format!("--json: unknown field {key}"))),
            }
        }
        Ok(draft)
    }

    /// Refuses what no Task can be, before anything is saved.
    fn checked(self) -> Result<Self, Failure> {
        if self.title.trim().is_empty() {
            return Err(usage("the Title is empty"));
        }
        if !tag::all_valid(&self.tags) {
            return Err(usage("a Tag is empty or has a forbidden character"));
        }
        Ok(self)
    }

    /// Saves it as its Parent's last Subtask if it has a Parent. A Parent or
    /// Blocker that is no Open Task fails before anything is saved; a failure
    /// after the Task exists deletes it again.
    fn save(self, tasks: &Tasks) -> Result<String, Failure> {
        let index = Index::new(tasks.rows()?);
        let id_of = |prefix: &String| index.resolve(prefix).map(|row| row.task.id.clone());
        let parent = self.parent.as_ref().map(id_of).transpose()?;
        let blockers = (self.blocked_by.iter())
            .map(id_of)
            .collect::<Result<Vec<_>, _>>()?;
        let (title, priority, tags, due) = (&self.title, self.priority, &self.tags, self.due);
        let task = match &parent {
            Some(parent) => tasks.create_subtask(parent, title, priority, tags, due)?,
            None => tasks.create(title, priority, tags, due)?,
        };
        let more = || -> Result<(), Failure> {
            if !self.description.trim().is_empty() {
                let Draft { description, .. } = &self;
                // Keeps the Tags the Task got from its Parent.
                tasks.edit(
                    &task.id,
                    &task.title,
                    description,
                    priority,
                    &task.tags,
                    due,
                )?;
            }
            if !blockers.is_empty() {
                tasks.set_blocked_by(&task.id, &blockers)?;
            }
            Ok(())
        };
        match more() {
            Ok(()) => Ok(task.id),
            Err(failure) => {
                let _ = tasks.close(&task.id).and_then(|()| tasks.commit());
                Err(failure)
            }
        }
    }
}

fn strings(value: &Value) -> Option<Vec<String>> {
    (value.as_array()?.iter())
        .map(|v| v.as_str().map(str::to_owned))
        .collect()
}
