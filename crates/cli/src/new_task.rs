//! `penta tasks new`: a Task from a Title with Quick Add Shortcuts and flags,
//! or from a Task object (`--json`).

use std::io::Read;

use penta_base::tag;
use penta_tasks::{Due, QuickAdd, Tasks};

use crate::ids::Index;
use crate::input::{self, read, usage};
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
            Some(p) => input::priority(p)?,
            None => quick.priority().unwrap_or(4),
        };
        let due = match args.value("--due")? {
            Some(d) => Some(input::due(d)?),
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

    /// The Task object without `id`; only `title` is needed.
    fn from_json(text: &str) -> Result<Self, Failure> {
        let fields = input::task_object(text, None)?;
        Ok(Self {
            title: fields.title.unwrap_or_default(),
            description: fields.description.unwrap_or_default(),
            priority: fields.priority.unwrap_or(4),
            tags: fields.tags.unwrap_or_default(),
            due: fields.due.flatten(),
            parent: fields.parent.flatten(),
            blocked_by: fields.blocked_by.unwrap_or_default(),
        })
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
                // Keeps the Tags the Task got from its Parent.
                let (id, title, description) = (&task.id, &task.title, &self.description);
                tasks.edit(id, title, description, priority, &task.tags, due)?;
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
