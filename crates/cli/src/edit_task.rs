//! `penta tasks edit`: field flags, a JSON patch, or Markdown replacing the
//! file. All or nothing: a refused change leaves the Task as it was.

use std::fs;
use std::io::{self, Read};
use std::path::PathBuf;
use std::process::Command;

use penta_base::item_id::ItemId;
use penta_base::markdown::attachment_targets;
use penta_base::random::Entropy;
use penta_base::tag;
use penta_tasks::{Error, Tasks};

use crate::ids::Index;
use crate::input::{self, Fields, read, usage};
use crate::{Args, Failure};

/// Every flag `edit` takes: `--markdown`, then those that change one field
/// each, which `--json` and `--markdown` replace.
pub(crate) const FLAGS: &[&str] = &[
    "--markdown",
    "--title",
    "--description",
    "--priority",
    "--due",
    "--add-tag",
    "--remove-tag",
    "--parent",
    "--blocked-by",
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
    let fields = FLAGS[1..].iter().filter(|f| args.has(f)).count();
    let (json, markdown) = (args.json_input(), args.has("--markdown"));
    let replacing = usize::from(json.is_some()) + usize::from(markdown);
    if replacing > 1 || (replacing == 1 && fields > 0) {
        return Err(usage(
            "--json, --markdown and the field flags replace each other",
        ));
    }
    if replacing + fields == 0 {
        let editor = editor.ok_or_else(|| {
            usage(
                "edit needs a field flag, --json <patch|-> or --markdown -, \
                 or $EDITOR in a terminal (see show --markdown)",
            )
        })?;
        edit_in_editor(&editor, &current.id, tasks)?;
    } else if markdown {
        let source = args
            .markdown_input()
            .ok_or_else(|| usage("--markdown takes -"))?;
        let text = read(source, stdin)?;
        tasks
            .replace_markdown(&current.id, &text)
            .map_err(refusal)?;
    } else {
        let patch = match json {
            Some(source) => Patch {
                fields: input::task_object(&read(source, stdin)?, Some(&current.id))?,
                ..Patch::default()
            },
            None => Patch::from_flags(args)?,
        };
        patch.apply(&index, &current.id, tasks)?;
    }
    // As in the app: what the Description no longer shows goes, unless another Task shows it.
    tasks.release_attachments(&attachment_targets(&current.description))?;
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
        let mut builder = fs::DirBuilder::new();
        #[cfg(unix)]
        std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
        builder.create(&folder)?;
        let copy = Self {
            path: folder.join(name),
            folder,
        };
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

/// The fields to change; `None` leaves a field alone. `tags` replaces the
/// Tags, then `add_tags` and `remove_tags` change them.
#[derive(Default)]
struct Patch {
    fields: Fields,
    add_tags: Vec<String>,
    remove_tags: Vec<String>,
}

impl Patch {
    fn from_flags(args: &Args) -> Result<Self, Failure> {
        let own = |v: Vec<&str>| v.into_iter().map(str::to_owned).collect::<Vec<_>>();
        let blockers = own(args.values("--blocked-by")?);
        let fields = Fields {
            title: args.value("--title")?.map(str::to_owned),
            description: args.value("--description")?.map(str::to_owned),
            priority: args.value("--priority")?.map(input::priority).transpose()?,
            due: match args.value("--due")? {
                Some(NONE) => Some(None),
                Some(d) => Some(Some(input::due(d)?)),
                None => None,
            },
            tags: None,
            parent: args
                .value("--parent")?
                .map(|p| (p != NONE).then(|| p.to_owned())),
            blocked_by: match blockers.as_slice() {
                [] => None,
                [none] if none == NONE => Some(Vec::new()),
                _ => Some(blockers),
            },
        };
        Ok(Self {
            fields,
            add_tags: own(args.values("--add-tag")?),
            remove_tags: own(args.values("--remove-tag")?),
        })
    }

    /// Saves the change to the Task `id`, or nothing: a failure restores the
    /// file as it was.
    fn apply(self, index: &Index, id: &str, tasks: &Tasks) -> Result<(), Failure> {
        let Self {
            fields,
            add_tags,
            remove_tags,
        } = self;
        let current = &index.resolve(id)?.task;
        let title = fields.title.unwrap_or_else(|| current.title.clone());
        if title.trim().is_empty() {
            return Err(usage("the Title is empty"));
        }
        let mut tags = fields.tags.unwrap_or_else(|| current.tags.clone());
        for added in add_tags {
            if !tags.contains(&added) {
                tags.push(added);
            }
        }
        tags.retain(|t| !remove_tags.contains(t));
        if !tag::all_valid(&tags) {
            return Err(usage("a Tag is empty or has a forbidden character"));
        }
        let id_of = |prefix: &String| index.resolve(prefix).map(|row| row.task.id.clone());
        let parent = (fields.parent.map(|p| p.as_ref().map(id_of).transpose())).transpose()?;
        let blockers = (fields.blocked_by)
            .map(|b| b.iter().map(id_of).collect::<Result<Vec<_>, _>>())
            .transpose()?;

        // The Tasks refuse a Parent and Blockers that clash only once one is
        // saved, so the other is undone from this snapshot.
        let before = tasks.markdown(id).map_err(refusal)?;
        let save = || -> Result<(), Failure> {
            match parent {
                Some(Some(parent)) => tasks.make_subtask(id, &parent).map(drop),
                Some(None) => tasks.make_top_level(id).map(drop),
                None => Ok(()),
            }
            .map_err(refusal)?;
            if let Some(blockers) = blockers {
                tasks.set_blocked_by(id, &blockers).map_err(refusal)?;
            }
            let description = fields
                .description
                .as_deref()
                .unwrap_or(&current.description);
            let priority = fields.priority.unwrap_or(current.priority);
            let due = fields.due.unwrap_or(current.due);
            let edited = tasks.edit(id, &title, description, priority, &tags, due);
            edited.map(drop).map_err(refusal)
        };
        save().inspect_err(|_| {
            let _ = tasks.replace_markdown(id, &before);
        })
    }
}
