//! `penta tasks edit`: field flags, a JSON patch, or Markdown replacing the
//! file. All or nothing: a refused change leaves the Task as it was.

use std::fs;
use std::io::{self, Read};
use std::path::PathBuf;
use std::process::Command;

use penta_base::item_id::ItemId;
use penta_base::json::{self, Value};
use penta_base::random::Entropy;
use penta_base::tag;
use penta_tasks::{Due, Error, Tasks};

use crate::ids::Index;
use crate::input::{self, read, strings, usage};
use crate::{Args, Failure};

/// The flags that change one field each; `--json` and `--markdown` replace them.
const FIELD_FLAGS: &[&str] = &[
    "--title",
    "--description",
    "--priority",
    "--due",
    "--add-tag",
    "--remove-tag",
    "--parent",
    "--blocked-by",
];

/// Every flag `edit` takes.
pub(crate) const FLAGS: &[&str] = &[
    "--title",
    "--description",
    "--priority",
    "--due",
    "--add-tag",
    "--remove-tag",
    "--parent",
    "--blocked-by",
    "--markdown",
];

/// The word that clears a Due date, a Parent or the Blockers.
const NONE: &str = "none";

/// Changes the Task `prefix` as the command line says and returns its Item ID.
pub(crate) fn edit(
    words: &[&str],
    args: &Args,
    stdin: &mut dyn Read,
    editor: Option<String>,
    tasks: &Tasks,
) -> Result<String, Failure> {
    let [prefix] = words else {
        return Err(usage(if words.is_empty() {
            "edit needs an <id>"
        } else {
            "edit takes one <id>"
        }));
    };
    let index = Index::new(tasks.rows()?);
    let current = &index.resolve(prefix)?.task;
    let fields = FIELD_FLAGS.iter().filter(|f| args.has(f)).count();
    let (json, markdown) = (args.json_input(), args.has("--markdown"));
    let replacing = usize::from(json.is_some()) + usize::from(markdown);
    if replacing + fields == 0 {
        let editor = editor.ok_or_else(|| {
            usage(
                "edit needs a field flag, --json <patch|-> or --markdown -, \
                 or $EDITOR in a terminal (see show --markdown)",
            )
        })?;
        edit_in_editor(&editor, &current.id, tasks)?;
        return Ok(current.id.clone());
    }
    if replacing > 1 || (replacing == 1 && fields > 0) {
        return Err(usage(
            "--json, --markdown and the field flags replace each other",
        ));
    }
    if markdown {
        let source = args
            .markdown_input()
            .ok_or_else(|| usage("--markdown takes -"))?;
        let text = read(source, stdin)?;
        tasks
            .replace_markdown(&current.id, &text)
            .map_err(refusal)?;
    } else {
        let patch = match json {
            Some(source) => Patch::from_json(&read(source, stdin)?, &current.id)?,
            None => Patch::from_flags(args)?,
        };
        patch.apply(&index, &current.id, tasks)?;
    }
    Ok(current.id.clone())
}

/// Lets the user edit a copy of the Task's Markdown with `editor`, then saves
/// it if it changed. A refused text, or an editor that fails, leaves the Task
/// as it was.
fn edit_in_editor(editor: &str, id: &str, tasks: &Tasks) -> Result<(), Failure> {
    let before = tasks.markdown(id)?;
    let copy = Copy::new(&format!("{id}.md"), &before)?;
    // Through the shell, so that `code -w` and quoted paths work as in `git`.
    let status = Command::new("sh")
        .args(["-c", &format!("{editor} \"$1\""), "sh"])
        .arg(&copy.path)
        .status()
        .map_err(|e| Failure::Failed(format!("could not run {editor}: {e}")))?;
    if !status.success() {
        return Err(Failure::Failed(format!(
            "{editor} failed; Task unchanged. Without an editor, use \
             `show --markdown` and `edit --markdown -`"
        )));
    }
    let after = fs::read_to_string(&copy.path)?;
    if after == before {
        return Ok(());
    }
    tasks
        .replace_markdown(id, &after)
        .map(drop)
        .map_err(refusal)
}

/// A file in a private temporary folder, removed with it.
struct Copy {
    folder: PathBuf,
    path: PathBuf,
}

impl Copy {
    fn new(name: &str, text: &str) -> io::Result<Self> {
        let unique = ItemId::new(&mut Entropy::from_system());
        let folder = std::env::temp_dir().join(format!("penta-edit-{unique}"));
        fs::create_dir(&folder)?;
        let copy = Self {
            path: folder.join(name),
            folder,
        };
        #[cfg(unix)]
        fs::set_permissions(
            &copy.folder,
            std::os::unix::fs::PermissionsExt::from_mode(0o700),
        )?;
        fs::write(&copy.path, text)?;
        Ok(copy)
    }
}

impl Drop for Copy {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.folder);
    }
}

/// Validation errors are the caller's to fix (usage); the rest are failures.
fn refusal(error: Error) -> Failure {
    match error {
        Error::NotATask
        | Error::IdChanged
        | Error::EmptyTitle
        | Error::InvalidTag
        | Error::InvalidDue => usage(error.to_string()),
        other => other.into(),
    }
}

/// The fields to change; `None` leaves a field alone. Parent and Blockers are
/// Item ID prefixes, as typed.
#[derive(Default)]
struct Patch {
    title: Option<String>,
    description: Option<String>,
    priority: Option<u8>,
    due: Option<Option<Due>>,
    /// Replaces the Tags; `add_tags` and `remove_tags` then change them.
    tags: Option<Vec<String>>,
    add_tags: Vec<String>,
    remove_tags: Vec<String>,
    parent: Option<Option<String>>,
    blocked_by: Option<Vec<String>>,
}

impl Patch {
    fn from_flags(args: &Args) -> Result<Self, Failure> {
        let own = |v: Vec<&str>| v.into_iter().map(str::to_owned).collect::<Vec<_>>();
        let blockers = own(args.values("--blocked-by")?);
        Ok(Self {
            title: args.value("--title")?.map(str::to_owned),
            description: args.value("--description")?.map(str::to_owned),
            priority: args.value("--priority")?.map(input::priority).transpose()?,
            due: match args.value("--due")? {
                Some(NONE) => Some(None),
                Some(d) => Some(Some(input::due(d)?)),
                None => None,
            },
            tags: None,
            add_tags: own(args.values("--add-tag")?),
            remove_tags: own(args.values("--remove-tag")?),
            parent: args
                .value("--parent")?
                .map(|p| (p != NONE).then(|| p.to_owned())),
            blocked_by: match blockers.as_slice() {
                [] => None,
                [none] if none == NONE => Some(Vec::new()),
                _ => Some(blockers),
            },
        })
    }

    /// A partial Task object: only the fields present change, `null` clears
    /// `description`, `due` and `parent`. An `id` must be the Task's own.
    fn from_json(text: &str, id: &str) -> Result<Self, Failure> {
        let value = json::parse(text).map_err(|e| usage(format!("--json: {e}")))?;
        let object = (value.as_object()).ok_or_else(|| usage("--json takes a Task object"))?;
        let mut patch = Self::default();
        for (key, v) in object.iter() {
            let wrong = || usage(format!("--json: {key} has the wrong type"));
            let text = || v.as_str().map(str::to_owned).ok_or_else(wrong);
            let optional = |f: &dyn Fn() -> Result<String, Failure>| match v {
                Value::Null => Ok(None),
                _ => f().map(Some),
            };
            match key {
                "id" if v.as_str() == Some(id) => {}
                "id" => return Err(usage(Error::IdChanged.to_string())),
                "title" => patch.title = Some(text()?),
                "description" => patch.description = Some(optional(&text)?.unwrap_or_default()),
                "priority" => {
                    let p = v.as_u64().filter(|p| (1..=4).contains(p));
                    patch.priority = Some(p.ok_or_else(wrong)? as u8);
                }
                "tags" => patch.tags = Some(strings(v).ok_or_else(wrong)?),
                "due" => {
                    let due = optional(&text)?;
                    patch.due = Some(due.map(|d| Due::parse(&d).ok_or_else(wrong)).transpose()?);
                }
                "parent" => patch.parent = Some(optional(&text)?),
                "blocked-by" => patch.blocked_by = Some(strings(v).ok_or_else(wrong)?),
                _ => return Err(usage(format!("--json: unknown field {key}"))),
            }
        }
        Ok(patch)
    }

    /// Saves the change to the Task `id`, or nothing: a failure restores the
    /// file as it was.
    fn apply(self, index: &Index, id: &str, tasks: &Tasks) -> Result<(), Failure> {
        let current = &index.resolve(id)?.task;
        let title = self.title.unwrap_or_else(|| current.title.clone());
        if title.trim().is_empty() {
            return Err(usage("the Title is empty"));
        }
        let mut tags = self.tags.unwrap_or_else(|| current.tags.clone());
        for added in self.add_tags {
            if !tags.contains(&added) {
                tags.push(added);
            }
        }
        tags.retain(|t| !self.remove_tags.contains(t));
        if !tag::all_valid(&tags) {
            return Err(usage("a Tag is empty or has a forbidden character"));
        }
        let id_of = |prefix: &String| index.resolve(prefix).map(|row| row.task.id.clone());
        let parent = self.parent.map(|p| p.as_ref().map(id_of).transpose());
        let blockers = self
            .blocked_by
            .map(|b| b.iter().map(id_of).collect::<Result<Vec<_>, _>>());

        let before = tasks.markdown(id).map_err(refusal)?;
        let save = || -> Result<(), Failure> {
            match parent.transpose()? {
                Some(Some(parent)) => tasks.make_subtask(id, &parent).map(drop),
                Some(None) => tasks.make_top_level(id).map(drop),
                None => Ok(()),
            }
            .map_err(refusal)?;
            if let Some(blockers) = blockers.transpose()? {
                tasks.set_blocked_by(id, &blockers).map_err(refusal)?;
            }
            let description = self.description.as_deref().unwrap_or(&current.description);
            let priority = self.priority.unwrap_or(current.priority);
            let due = self.due.unwrap_or(current.due);
            let edited = tasks.edit(id, &title, description, priority, &tags, due);
            edited.map(drop).map_err(refusal)
        };
        save().inspect_err(|_| {
            let _ = tasks.replace_markdown(id, &before);
        })
    }
}
