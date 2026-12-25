//! The Tasks store: a folder of `<id>.md` files.

mod attachments;
#[cfg(test)]
mod benchmarks;
mod filters;

use filters::all_in_order;
pub(crate) use filters::is_filter;
pub use filters::{Direction, Filter, FilterSort, FilterSortKey};

use crate::due::{Due, Now};
use crate::notifications::{self, DueNotification};

use crate::query::QueryError;
use penta_base::clock::{iso8601, now_ms};
use penta_base::files::{DiskFiles, Files};
use penta_base::folder_cache::FolderCache;
use penta_base::front_matter::{Document, Value};
use penta_base::item_id::ItemId;
use penta_base::markdown::{attachment_targets, title_text};
use penta_base::random::Entropy;
use penta_base::tag;
use penta_base::tag_store::TagStore;
use penta_base::tags::{Suggestions, Tags};
use penta_search::{Needle, Snippet, start_of};
use std::cmp::Ordering;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::fs;
use std::io;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

const DEFAULT_PRIORITY: u8 = 4;
const TAGS: &str = "tags";
const BLOCKED_BY: &str = "blocked-by";
const CREATED: &str = "created";
const SUBTASK_POSITION: &str = "subtask-position";
const DUE: &str = "due";

/// A Task another Task is Blocked by.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Blocker {
    pub id: String,
    pub title: String,
}

/// An Open Task as the lists show it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Task {
    pub id: String,
    pub title: String,
    /// 1 (highest) to 4, the default.
    pub priority: u8,
    /// The day it is due, if it has one.
    pub due: Option<Due>,
    /// Plain text, the file's body; empty if there is none.
    pub description: String,
    /// Valid Tags, in the order they were added.
    pub tags: Vec<String>,
    /// The Parent's ID, if this is a Subtask.
    pub parent: Option<String>,
    /// Whether it's Blocked by any Task. Only listings fill this and
    /// `blocked_by`; a Task a change returns has neither.
    pub blocked: bool,
    /// The Open Tasks it's Blocked by, in the order they were added; a Closed
    /// one, pending or Deleted, is left out.
    pub blocked_by: Vec<Blocker>,
}

impl Task {
    /// The Title as plain text: a link shows only its text (`title_text`).
    pub fn plain_title(&self) -> String {
        title_text(&self.title)
    }
}

/// What `Tasks::create` makes a Task of.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewTask {
    /// Trimmed and kept to one line (line breaks become spaces).
    pub title: String,
    pub description: String,
    /// Clamped to 1 (highest) to 4.
    pub priority: u8,
    /// Put on after those of the Parent, each once.
    pub tags: Vec<String>,
    pub due: Option<Due>,
    /// The Open Task it is a Subtask of. It starts with its Parent's Tags
    /// (later changes to either leave the other alone).
    pub parent: Option<String>,
    /// The Tasks it is Blocked by; those that no longer exist are dropped.
    pub blocked_by: Vec<String>,
}

impl NewTask {
    /// A top-level Task of the default Priority with nothing but a Title.
    pub fn titled(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            description: String::new(),
            priority: DEFAULT_PRIORITY,
            tags: Vec::new(),
            due: None,
            parent: None,
            blocked_by: Vec::new(),
        }
    }
}

/// The rows of a Filter under one heading: those of the Tag `tag`, or, if
/// `None`, those of no Group.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Group {
    pub tag: Option<String>,
    pub rows: Vec<Row>,
}

/// A Task as one row of a flat list, with what its markers show.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub task: Task,
    /// The Title of its Parent (whose ID is `task.parent`), if it is a Subtask.
    pub parent_title: Option<String>,
    /// How many of its direct Subtasks are still Open.
    pub open_subtasks: u32,
}

#[derive(Debug)]
pub enum Error {
    /// The Title is empty or only whitespace.
    EmptyTitle,
    /// A Tag with a forbidden character, or empty, or a misplaced `/`.
    InvalidTag,
    /// The Due date is no real day, or its time no time of day.
    InvalidDue,
    /// A Task can't be Blocked by itself.
    BlockedByItself,
    /// A Task can't be Blocked by its Parent.
    BlockedByParent,
    /// A Task can't be Blocked by one of its Subtasks.
    BlockedBySubtask,
    /// The Blocked by would make Tasks wait on each other.
    BlockedByLoop,
    /// A Filter needs a Title.
    EmptyFilterTitle,
    /// The Query of a Filter can't be read.
    InvalidQuery(QueryError),
    /// The Group by of a Filter names a Tag that doesn't exist.
    UnknownGroupByTag(String),
    /// The Group by of a Filter holds something that isn't a Tag: a Wildcard,
    /// or text a Tag can't be.
    InvalidGroupByTag(String),
    /// A Subtask only moves among its siblings: the Task to move isn't a
    /// Subtask, or the Task to move before isn't its sibling.
    NotASibling,
    /// A Task can't be a Subtask of itself or of one of its own Subtasks.
    SubtaskOfItself,
    /// Markdown that doesn't read as a Task.
    NotATask,
    /// Markdown that has another `id` than the Task it replaces.
    IdChanged,
    Io(io::Error),
}

impl Error {
    /// As an `io::Error`, for the callers that have no other kind.
    fn into_io(self) -> io::Error {
        match self {
            Self::Io(e) => e,
            other => io::Error::other(other.to_string()),
        }
    }
}

impl From<io::Error> for Error {
    fn from(e: io::Error) -> Self {
        Self::Io(e)
    }
}

impl From<io::ErrorKind> for Error {
    fn from(kind: io::ErrorKind) -> Self {
        Self::Io(kind.into())
    }
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmptyTitle => f.write_str("A Task needs a Title."),
            Self::InvalidTag => {
                f.write_str("A Tag uses a-z, 0-9, - and /, and doesn't start or end with /.")
            }
            Self::InvalidDue => f.write_str("The Due date isn't a real day and time."),
            Self::BlockedByItself => f.write_str("A Task can't be Blocked by itself."),
            Self::BlockedByParent => f.write_str("A Task can't be Blocked by its Parent."),
            Self::BlockedBySubtask => f.write_str("A Task can't be Blocked by its Subtask."),
            Self::BlockedByLoop => f.write_str("Tasks can't be Blocked by each other in a loop."),
            Self::NotASibling => f.write_str("A Subtask moves only among its siblings."),
            Self::SubtaskOfItself => {
                f.write_str("A Task can't be a Subtask of itself or of its own Subtask.")
            }
            Self::NotATask => f.write_str("The Markdown isn't a Task."),
            Self::IdChanged => f.write_str("A Task keeps its id."),
            Self::EmptyFilterTitle => f.write_str("A Filter needs a Title."),
            Self::InvalidQuery(e) => e.fmt(f),
            Self::UnknownGroupByTag(tag) => write!(f, "Group by: @{tag} doesn't exist."),
            Self::InvalidGroupByTag(text) => write!(f, "Group by: “{text}” isn't a Tag."),
            Self::Io(e) => e.fmt(f),
        }
    }
}

impl std::error::Error for Error {}

/// A Task that text search found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found {
    pub task: Task,
    /// When it last changed, as UTC ISO 8601.
    pub updated: String,
    /// Around the first match in the Description; the Description's start,
    /// with no match marked, where only the Title matched.
    pub snippet: Snippet,
    pub title_matched: bool,
}

/// The Tasks in one folder (`Tasks` in the app's storage).
#[derive(Debug)]
pub struct Tasks {
    files: Arc<dyn Files>,
    root: PathBuf,
    /// The Tasks Closed but not yet Deleted, which `revert` can still take back.
    pending: Mutex<Vec<ItemId>>,
    tags: TagStore,
    /// What the Task files hold.
    read: FolderCache<Node, Loaded>,
    /// Whole seconds of the last `created` given here.
    last_created: AtomicU64,
}

impl Tasks {
    /// The folder's name, in the app's storage and in the cloud.
    pub const FOLDER: &'static str = "Tasks";

    /// The files the Tasks are read from, by their paths in the app's storage, `*` standing
    /// for any name: for a client that reads them into a `MemoryFiles`. Attachments are none.
    pub fn text_files() -> Vec<String> {
        let (tasks, filters) = (Self::FOLDER, Self::FILTERS_FOLDER);
        let items = [tasks, filters].map(|folder| format!("{folder}/*.md"));
        items.into_iter().chain([Tags::FILE.to_owned()]).collect()
    }

    /// Opens the Tasks in `root`, creating the folder if needed.
    pub fn open(root: impl Into<PathBuf>) -> io::Result<Self> {
        let root = root.into();
        fs::create_dir_all(&root)?;
        Ok(Self::open_in(Arc::new(DiskFiles), root))
    }

    /// The Tasks in `root` on any `files`, which must hold the folder `root`
    /// (an empty one is none).
    pub fn open_in(files: Arc<dyn Files>, root: impl Into<PathBuf>) -> Self {
        let root = root.into();
        Self {
            tags: TagStore::beside(files.clone(), &root),
            read: FolderCache::new(files.clone(), root.clone(), ".md", read_node, Loaded::of),
            files,
            root,
            pending: Mutex::default(),
            last_created: AtomicU64::new(0),
        }
    }

    /// Creates the Task `new` describes, in one write; Tags that are new join
    /// the Tags file. A Subtask goes to the end of its Parent's Subtask order.
    /// Fails, before saving anything, with `EmptyTitle`, `InvalidTag` for any
    /// invalid Tag, `InvalidDue`, `NotFound` for a Parent that is no Open Task,
    /// or `BlockedByParent`.
    pub fn create(&self, new: NewTask) -> Result<Task, Error> {
        let title = checked_title(&new.title)?;
        if new.due.is_some_and(|d| !d.is_valid()) {
            return Err(Error::InvalidDue);
        }
        if !tag::all_valid(&new.tags) {
            return Err(Error::InvalidTag);
        }
        // Another run (the CLI) may have created Tasks this store never saw.
        let nodes = self.load()?;
        let parent = match &new.parent {
            Some(id) => Some(nodes.get(id).ok_or(io::ErrorKind::NotFound)?),
            None => None,
        };
        if parent.is_some_and(|p| new.blocked_by.contains(&p.task.id)) {
            return Err(Error::BlockedByParent);
        }
        let inherited = parent.map_or(&[][..], |p| &p.task.tags);
        let tags = distinct(inherited.iter().chain(&new.tags));
        let blockers = distinct((new.blocked_by.iter()).filter(|id| nodes.contains_key(*id)));

        let mut file = Document::default();
        // First in the file; the real one follows once it is known to be free.
        file.set_scalar("id", "");
        file.set_scalar("title", title);
        file.set_scalar("priority", new.priority.clamp(1, 4).to_string());
        set_due(&mut file, new.due);
        if let Some(parent) = parent {
            let keys: Vec<f64> = (subtask_order(&nodes, &parent.task.id).iter())
                .filter_map(|n| n.subtask_position)
                .collect();
            file.set_scalar("parent", &parent.task.id);
            file.set_scalar(SUBTASK_POSITION, end_key(&keys).to_string());
        }
        set_list(&mut file, TAGS, tags.clone());
        set_list(&mut file, BLOCKED_BY, blockers);
        set_description(&mut file, &new.description);

        self.tags.put_on(tags)?;
        self.insert(file, &nodes)
    }

    /// Now in ms, but at least a second after the last Task created here and
    /// after every readable `created` of `nodes`, which another run (the CLI)
    /// may have written, so that `created` (whole seconds) keeps the order of
    /// creation.
    fn next_created(&self, nodes: &Nodes) -> f64 {
        let latest = (nodes.values())
            .filter_map(|node| node.created.as_deref().and_then(created_seconds))
            .max()
            .map_or(0, |latest| u64::try_from(latest + 1).unwrap_or(0));
        let now = ((now_ms() / 1000.0).floor() as u64).max(latest);
        let next = |last: u64| now.max(last + 1);
        let last = (self.last_created)
            .try_update(Relaxed, Relaxed, |last| Some(next(last)))
            .unwrap_or_else(|last| last);
        next(last) as f64 * 1000.0
    }

    /// Saves the new Task `file` under a fresh Item ID. No Filter is written: a
    /// Task without a place follows the placed ones by `created`.
    fn insert(&self, mut file: Document, nodes: &Nodes) -> Result<Task, Error> {
        let mut entropy = Entropy::from_system();
        loop {
            let id = ItemId::new(&mut entropy);
            file.set_scalar("id", id.as_str());
            let now = self.next_created(nodes);
            file.set_scalar(CREATED, iso8601(now));
            file.set_scalar("updated", iso8601(now));
            match self.write(&id, &file, Overwrite::No) {
                Ok(()) => return Ok(task_of(&file).ok_or(io::ErrorKind::InvalidData)?),
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {}
                Err(e) => return Err(e.into()),
            }
        }
    }

    /// Sets the Title, Description, Priority, Tags and Due date of the Open Task
    /// `id` to exactly the values given (`None` clears the Due date, and its
    /// time with it), and bumps `updated`, all in one write; one
    /// that changes nothing writes nothing. The Title is trimmed and kept to
    /// one line (as in `create`); an empty one keeps the saved Title. A
    /// Priority outside 1 to 4 is clamped. Tags not in `tags` are removed, kept
    /// ones stay in place and new ones follow in the order given and join the
    /// Tags file. Every other property, known or not, stays as it was. Fails
    /// with `NotFound` if there is no such Task, `InvalidTag` for any invalid
    /// Tag or `InvalidDue`, before saving anything.
    pub fn edit(
        &self,
        id: &str,
        title: &str,
        description: &str,
        priority: u8,
        tags: &[String],
        due: Option<Due>,
    ) -> Result<Task, Error> {
        if !tag::all_valid(tags) {
            return Err(Error::InvalidTag);
        }
        if due.is_some_and(|d| !d.is_valid()) {
            return Err(Error::InvalidDue);
        }
        let title = checked_title(title).ok();
        let priority = priority.clamp(1, 4);
        self.modify(id, |file| {
            if let Some(title) = &title {
                file.set_scalar("title", title);
            }
            file.set_scalar("priority", priority.to_string());
            // Only when it differs: a value other tools wrote that `due_of`
            // can't read stays until the user sets a Due date.
            if due_of(file) != due {
                set_due(file, due);
            }
            let saved = tags_of(file);
            let set = tag::set_exactly(&saved, tags);
            // Rewritten only when they differ: `tags_of` drops invalid Tags
            // other tools wrote, which an edit of the Title must not remove.
            if set != saved {
                set_list(file, TAGS, set);
            }
            set_description(file, description);
        })
    }

    /// Sets only the Priority (clamped to 1 to 4) of the Open Task `id`, as
    /// `edit` does. Fails with `NotFound` if there is no such Task.
    pub fn set_priority(&self, id: &str, priority: u8) -> Result<Task, Error> {
        let priority = priority.clamp(1, 4);
        self.modify(id, |file| {
            if priority_of(file) != priority {
                file.set_scalar("priority", priority.to_string());
            }
        })
    }

    /// Moves the Open Subtask `id` before its sibling `before` in its Subtask
    /// order, or after its last sibling if that is `None`; `before` is the
    /// Subtask itself: nothing changes. Usually only its file is written, as
    /// for Tasks (see `place`). Fails with `NotFound` for an unknown Task and
    /// `NotASibling` for a top-level Task or a `before` that isn't a sibling,
    /// before saving anything.
    pub fn move_subtask(&self, id: &str, before: Option<&str>) -> Result<Task, Error> {
        let nodes = self.load()?;
        let moved = nodes.get(id).ok_or(io::ErrorKind::NotFound)?;
        let parent = moved.task.parent.as_deref().ok_or(Error::NotASibling)?;
        if before != Some(id) {
            let anchor = before.map_or(Anchor::End, Anchor::Before);
            self.place_subtask(&nodes, moved, parent, anchor)?;
        }
        Ok(moved.task.clone())
    }

    /// Makes the Open Task `id` a Subtask of the Open Task `parent`, last in
    /// its Subtask order, writing only its file. Its Tags and its own
    /// Subtasks stay; `parent` being its Parent already changes nothing.
    /// Fails with `NotFound` for an unknown Task, or `SubtaskOfItself` for
    /// `id` itself or one of its Subtasks at any depth, before saving anything.
    pub fn make_subtask(&self, id: &str, parent: &str) -> Result<Task, Error> {
        let nodes = self.load()?;
        let moved = nodes.get(id).ok_or(io::ErrorKind::NotFound)?;
        nodes.get(parent).ok_or(io::ErrorKind::NotFound)?;
        if open_subtree(&nodes, id)
            .iter()
            .any(|s| s.as_str() == parent)
        {
            return Err(Error::SubtaskOfItself);
        }
        if moved.task.parent.as_deref() == Some(parent) {
            return Ok(moved.task.clone());
        }
        let keys: Vec<f64> = (subtask_order(&nodes, parent).iter())
            .filter_map(|n| n.subtask_position)
            .collect();
        let position = end_key(&keys).to_string();
        self.modify(id, |file| {
            file.set_scalar("parent", parent);
            file.set_scalar(SUBTASK_POSITION, position);
        })
    }

    /// Makes the Open Task `id` top-level, writing only its file; one that is
    /// top-level already changes nothing. Fails with `NotFound` if there is no
    /// such Task.
    pub fn make_top_level(&self, id: &str) -> Result<Task, Error> {
        self.modify(id, |file| {
            file.remove("parent");
            file.remove(SUBTASK_POSITION);
        })
    }

    /// The file of the Open Task `id`: its front matter and Description. Fails
    /// with `NotFound` if there is no such Task.
    pub fn markdown(&self, id: &str) -> Result<String, Error> {
        let id = ItemId::parse(id).ok_or(io::ErrorKind::NotFound)?;
        Ok(self.read_open(&id)?.0.render())
    }

    /// Replaces the file of the Open Task `id` with `text`, as `markdown`
    /// returns it: text that is the same writes nothing, other text bumps
    /// `updated`. Fails with `NotATask` for text that isn't a Task (or whose
    /// Priority isn't 1 to 4), `IdChanged` for another `id`, `EmptyTitle`,
    /// `InvalidTag`, `InvalidDue`, the refusals of `make_subtask` and
    /// `set_blocked_by` for a new Parent or Blocker, and `NotFound` if there
    /// is no such Task, all before saving anything. A new Parent makes it the
    /// last Subtask there, as `make_subtask` does, unless `text` changes the
    /// Subtask position too (as a snapshot of an earlier state does).
    pub fn replace_markdown(&self, id: &str, text: &str) -> Result<Task, Error> {
        let mut new = Document::parse(text)
            .filter(is_task)
            .ok_or(Error::NotATask)?;
        if new.scalar("id") != Some(id) {
            return Err(Error::IdChanged);
        }
        checked_title(new.scalar("title").unwrap_or_default())?;
        if new
            .scalar("priority")
            .is_some_and(|p| !matches!(p, "1" | "2" | "3" | "4"))
        {
            return Err(Error::NotATask);
        }
        if !tag::all_valid(new.list(TAGS).unwrap_or_default()) {
            return Err(Error::InvalidTag);
        }
        if new.scalar(DUE).is_some_and(|d| Due::parse(d).is_none()) {
            return Err(Error::InvalidDue);
        }
        let mut nodes = Nodes::clone(&*self.load()?);
        let old = nodes.get(id).ok_or(io::ErrorKind::NotFound)?;
        let (old_parent, old_blockers) = (old.task.parent.clone(), old.blocked_by.clone());
        let parent = (new.scalar("parent").filter(|p| !p.is_empty())).map(str::to_owned);
        let position: Option<f64> = new.scalar(SUBTASK_POSITION).and_then(|p| p.parse().ok());
        if parent != old_parent {
            if let Some(parent) = &parent {
                nodes.get(parent).ok_or(io::ErrorKind::NotFound)?;
                if open_subtree(&nodes, id)
                    .iter()
                    .any(|s| s.as_str() == parent)
                {
                    return Err(Error::SubtaskOfItself);
                }
                let keys: Vec<f64> = (subtask_order(&nodes, parent).iter())
                    .filter_map(|n| n.subtask_position)
                    .collect();
                if position == old.subtask_position {
                    new.set_scalar(SUBTASK_POSITION, end_key(&keys).to_string());
                }
            } else {
                new.remove(SUBTASK_POSITION);
            }
        }
        // New Blockers are checked against the new Parent.
        if let Some(node) = nodes.get_mut(id) {
            Arc::make_mut(node).task.parent = parent;
        }
        for blocker in blockers_of(&new) {
            if !old_blockers.contains(&blocker)
                && let Some(refusal) = blocker_refusal(&nodes, id, &blocker)
            {
                return Err(refusal);
            }
        }
        self.modify(id, |file| *file = new)
    }

    /// Puts the Subtask `moved` of `parent` at `anchor` among its siblings in
    /// the Subtask order, writing the Task files whose keys change.
    fn place_subtask(
        &self,
        nodes: &Nodes,
        moved: &Node,
        parent: &str,
        anchor: Anchor,
    ) -> Result<(), Error> {
        let mut siblings = subtask_order(nodes, parent);
        let from = siblings.iter().position(|n| n.task.id == moved.task.id);
        siblings.retain(|n| n.task.id != moved.task.id);
        let index_of =
            |id: &str| (siblings.iter().position(|n| n.task.id == id)).ok_or(Error::NotASibling);
        let at = match anchor {
            Anchor::End => siblings.len(),
            Anchor::Before(id) => index_of(id)?,
            Anchor::After(id) => index_of(id)? + 1,
        };
        if from == Some(at) {
            return Ok(());
        }
        let keys: Vec<Option<f64>> = siblings.iter().map(|n| n.subtask_position).collect();
        let placement = place_among(&keys, at);
        for (at, key) in placement.shifted {
            self.set_subtask_position(&siblings[at].task.id, key)?;
        }
        self.set_subtask_position(&moved.task.id, placement.position)
    }

    fn set_subtask_position(&self, id: &str, position: f64) -> Result<(), Error> {
        let key = position.to_string();
        self.modify(id, |file| file.set_scalar(SUBTASK_POSITION, key))
            .map(drop)
    }

    /// Closes the Open Task `id` and its Open Subtasks, Done or Rejected
    /// alike: they leave the lists at once, but nothing is Deleted until
    /// `commit`, and `revert` leaves no trace. Closes pile up until either.
    /// Fails with `NotFound` if there is no such Open Task.
    pub fn close(&self, id: &str) -> Result<(), Error> {
        let nodes = self.shown()?;
        nodes.get(id).ok_or(io::ErrorKind::NotFound)?;
        self.pending().extend(open_subtree(&nodes, id));
        Ok(())
    }

    /// Drops the pending Closes, as if they never happened.
    pub fn revert(&self) {
        self.pending().clear();
    }

    /// Deletes the files of the pending Closes: the Tasks and their Open
    /// Subtasks, and their Attachments no other Task shows. One Deleted meanwhile,
    /// e.g. by Sync, is already as wanted; where another Device edited one
    /// meanwhile, the Delete wins on Sync (ADR-0020).
    pub fn commit(&self) -> Result<(), Error> {
        let ids = std::mem::take(&mut *self.pending());
        if ids.is_empty() {
            return Ok(());
        }
        let images: Vec<String> = (ids.iter())
            .filter_map(|id| Some(self.read_open(id).ok()?.1))
            .flat_map(|task| attachment_targets(&task.description))
            .collect();
        for id in ids {
            match self.files.remove(&self.path(&id)) {
                Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e.into()),
                _ => {}
            }
        }
        Ok(self.release_attachments(&images)?)
    }

    fn pending(&self) -> MutexGuard<'_, Vec<ItemId>> {
        self.pending.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Adds `tag` to the Open Task `id`, as a Tag it already has: nothing
    /// changes. Fails with `InvalidTag` for an invalid Tag and `NotFound` if
    /// there is no such Task.
    pub fn add_tag(&self, id: &str, tag: &str) -> Result<Task, Error> {
        if !tag::is_valid(tag) {
            return Err(Error::InvalidTag);
        }
        self.modify(id, |file| {
            let mut tags = tags_of(file);
            if !tags.iter().any(|t| t == tag) {
                tags.push(tag.to_owned());
                set_list(file, TAGS, tags);
            }
        })
    }

    /// Removes `tag` from the Open Task `id`; a Tag it doesn't have is
    /// ignored. Fails with `NotFound` if there is no such Task.
    pub fn remove_tag(&self, id: &str, tag: &str) -> Result<Task, Error> {
        self.modify(id, |file| {
            let mut tags = tags_of(file);
            tags.retain(|t| t != tag);
            set_list(file, TAGS, tags);
        })
    }

    /// Adds `tag` to the Open Task `id` if it lacks it, else removes it. Fails
    /// as `add_tag` does.
    pub fn toggle_tag(&self, id: &str, tag: &str) -> Result<Task, Error> {
        if !tag::is_valid(tag) {
            return Err(Error::InvalidTag);
        }
        self.modify(id, |file| {
            let mut tags = tags_of(file);
            match tags.iter().position(|t| t == tag) {
                Some(at) => drop(tags.remove(at)),
                None => tags.push(tag.to_owned()),
            }
            set_list(file, TAGS, tags);
        })
    }

    /// Makes the Open Task `id` Blocked by exactly `blockers`, in that order,
    /// in one write. Entries naming no Task any more are dropped. Fails with
    /// `NotFound` if there is no such Task, and, saving nothing, with
    /// `BlockedByItself`, `BlockedByParent`, `BlockedBySubtask` or
    /// `BlockedByLoop` (a new Blocker is itself Blocked by `id`, directly or
    /// through others) for a new Blocker that makes no sense. Blockers it has
    /// already are not checked again.
    pub fn set_blocked_by(&self, id: &str, blockers: &[String]) -> Result<Task, Error> {
        let nodes = self.load()?;
        let task = nodes.get(id).ok_or(io::ErrorKind::NotFound)?;
        let mut wanted: Vec<String> = Vec::new();
        for blocker in blockers {
            if wanted.contains(blocker) {
                continue;
            }
            if !task.blocked_by.contains(blocker)
                && let Some(refusal) = blocker_refusal(&nodes, id, blocker)
            {
                return Err(refusal);
            }
            wanted.push(blocker.clone());
        }
        self.modify(id, |file| set_list(file, BLOCKED_BY, wanted))
    }

    /// The Open Tasks, as rows, that the Open Task `id` could be
    /// Blocked by: those `set_blocked_by` accepts, minus the ones it is Blocked by
    /// already. Fails with `NotFound` if there is no such Task.
    pub fn blocker_candidates(&self, id: &str) -> Result<Vec<Row>, Error> {
        let nodes = self.load()?;
        let task = nodes.get(id).ok_or(io::ErrorKind::NotFound)?;
        let mut rows = self.rows()?;
        rows.retain(|row| {
            let candidate = &row.task;
            !task.blocked_by.contains(&candidate.id)
                && blocker_refusal(&nodes, id, &candidate.id).is_none()
        });
        Ok(rows)
    }

    /// What a Tag field offers for the typed `query`, see `Tags::suggest`.
    /// Reads the Tags file only, so a Tag no Task carries any more is found too.
    pub fn suggest_tags(&self, query: &str, leave_out: &[String]) -> io::Result<Suggestions> {
        Ok(self.tags.read().suggest(query, leave_out))
    }

    /// Every known Tag with its Tag Color.
    pub fn tags(&self) -> Tags {
        self.tags.read()
    }

    /// Gives the Tag its Tag Color (`#rrggbb`), or Default for `None`. A Tag
    /// that isn't known is left alone; a malformed color is `InvalidData`.
    pub fn set_tag_color(&self, tag: &str, color: Option<&str>) -> io::Result<()> {
        self.tags.change(|tags| {
            let known = tags.contains(tag);
            if known && !tags.set_color(tag, color, &iso8601(now_ms())) {
                return Err(io::Error::new(io::ErrorKind::InvalidData, "not #rrggbb"));
            }
            Ok(known)
        })
    }

    /// Resets the Relevance of `tag` to 0; an unknown Tag is left alone.
    pub fn reset_tag_relevance(&self, tag: &str) -> io::Result<()> {
        self.tags.change(|tags| Ok(tags.reset_relevance(tag)))
    }

    /// Deletes `tag`: removes it from every Task and every Filter's Group by
    /// (with its places), then forgets it and its Tag Color. In that order, so
    /// that repeating it after an interruption finishes the job.
    pub fn delete_tag(&self, tag: &str) -> io::Result<()> {
        self.remove_tag_everywhere(tag)?;
        self.remove_from_group_bys(tag)?;
        self.forget_tag(tag)
    }

    /// Removes `tag` from every Task, saving each changed file with a new
    /// `updated`. The Tags are left alone; repeating it after an interruption
    /// finishes the job.
    fn remove_tag_everywhere(&self, tag: &str) -> io::Result<()> {
        self.retag_everywhere(tag, |tags| {
            tags.iter().filter(|t| *t != tag).cloned().collect()
        })
    }

    /// Renames the known `old` to the valid `new`: the Tag keeps its Tag Color
    /// and Relevance (a known `new` is merged into: it keeps its Tag Color, the
    /// Relevances add up), and every Task carrying it carries `new` in
    /// its place, with a new `updated`; so do the Queries and Group bys of the
    /// Filters, which keep the Group's places. `InvalidInput`, changing nothing, for
    /// anything else (see `Tags::rename`). The Tags go first, so that
    /// repeating an interrupted Rename keeps the Tag Color; a Task still
    /// carrying `old` brings it back, grey (ADR-0023).
    pub fn rename_tag(&self, old: &str, new: &str) -> io::Result<()> {
        let mut renamed = false;
        self.tags.change(|tags| {
            renamed = tags.rename(old, new, &iso8601(now_ms()));
            Ok(renamed)
        })?;
        if !renamed {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        self.retag_everywhere(old, |tags| tag::rename_in(tags, old, new))?;
        self.rename_in_filters(old, new)
    }

    /// Gives every Task carrying `tag` the Tags `retagged` makes of its own,
    /// saving each changed file with a new `updated`. Other Tasks aren't
    /// written, and the Tags file isn't touched.
    fn retag_everywhere(
        &self,
        tag: &str,
        retagged: impl Fn(&[String]) -> Vec<String>,
    ) -> io::Result<()> {
        for listed in self.files.list(&self.root)? {
            let Some(id) = listed.name.strip_suffix(".md").and_then(ItemId::parse) else {
                continue;
            };
            let Some(mut file) = (self.files.read(&self.path(&id)).ok())
                .and_then(|text| Document::parse(&text))
                .filter(is_task)
            else {
                continue;
            };
            let tags = file.list(TAGS).unwrap_or_default().to_vec();
            if tags.iter().any(|t| t == tag) {
                set_list(&mut file, TAGS, retagged(&tags));
                file.set_scalar("updated", iso8601(now_ms()));
                self.write(&id, &file, Overwrite::Yes)?;
            }
        }
        Ok(())
    }

    /// Forgets `tag` and its Tag Color. A Task or Group by still carrying it
    /// brings it back, grey (ADR-0023).
    fn forget_tag(&self, tag: &str) -> io::Result<()> {
        self.tags.change(|tags| Ok(tags.forget(tag)))
    }

    /// The file of the Open Task `id` and the Task it describes.
    fn read_open(&self, id: &ItemId) -> Result<(Document, Task), Error> {
        let file = Document::parse(&self.files.read(&self.path(id))?)
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "unreadable Task"))?;
        let task = task_of(&file).ok_or(io::ErrorKind::NotFound)?;
        Ok((file, task))
    }

    /// Applies `change` to the Open Task `id`, bumps `updated` and saves; a
    /// change that leaves the file as it was writes nothing, so that saving as
    /// the user goes keeps Sync quiet. Every property `change` leaves alone,
    /// known or not, stays as it was.
    fn modify(&self, id: &str, change: impl FnOnce(&mut Document)) -> Result<Task, Error> {
        let id = ItemId::parse(id).ok_or(io::ErrorKind::NotFound)?;
        let file = self.rewrite(&id, change)?;
        Ok(task_of(&file).ok_or(io::ErrorKind::InvalidData)?)
    }

    /// `modify` for a change that may leave the Task no longer Open.
    fn rewrite(&self, id: &ItemId, change: impl FnOnce(&mut Document)) -> Result<Document, Error> {
        let (mut file, _) = self.read_open(id)?;
        let before = file.render();
        let tags_before = tags_of(&file);
        change(&mut file);
        self.drop_missing_blockers(&mut file);
        if file.render() != before {
            let put_on = tags_of(&file)
                .into_iter()
                .filter(|t| !tags_before.contains(t));
            self.tags.put_on(put_on)?;
            file.set_scalar("updated", iso8601(now_ms()));
            self.write(id, &file, Overwrite::Yes)?;
        }
        Ok(file)
    }

    /// Forgets the Blocked by that point at a Task that no longer exists.
    fn drop_missing_blockers(&self, file: &mut Document) {
        let blockers = blockers_of(file);
        let kept: Vec<String> = blockers
            .iter()
            .filter(|b| ItemId::parse(b).is_some_and(|b| self.files.exists(&self.path(&b))))
            .cloned()
            .collect();
        if kept.len() != blockers.len() {
            set_list(file, BLOCKED_BY, kept);
        }
    }

    /// Every Open Task, Subtasks included, as one flat list in the order
    /// created, the Subtasks of one Parent in their Subtask order; a pending
    /// Close is gone already. Structure Sync left
    /// broken is repaired here, not in the files.
    pub fn rows(&self) -> io::Result<Vec<Row>> {
        let nodes = self.shown()?;
        Ok(rows_of(&nodes, all_in_order(&nodes)))
    }

    /// The Open Task `id` as `rows` shows it; `None` if there is none.
    pub fn row(&self, id: &str) -> io::Result<Option<Row>> {
        let nodes = self.shown()?;
        let found = nodes.get(id).map(Arc::as_ref).into_iter().collect();
        Ok(rows_of(&nodes, found).pop())
    }

    /// The notifications to register for the Open Tasks at `now`; see
    /// `notifications::plan`.
    pub fn notifications(&self, now: Now) -> io::Result<Vec<DueNotification>> {
        let tasks: Vec<Task> = self.rows()?.into_iter().map(|row| row.task).collect();
        Ok(notifications::plan(&tasks, now))
    }

    /// The Open Tasks whose Title or Description has `query`, ignoring case
    /// and accents, anywhere in a word, as typed. Those matching in the Title
    /// come first, then those matching only in the Description, each newest
    /// `updated` first. A blank query finds nothing.
    pub fn search(&self, query: &str) -> io::Result<Vec<Found>> {
        let Some(needle) = Needle::new(query) else {
            return Ok(Vec::new());
        };
        let mut hits = Vec::new();
        for node in self.shown()?.values() {
            // What is shown, so the text of a link is found and not its address.
            let title_matched = needle.find(&node.task.plain_title()).is_some();
            let snippet = match needle.find(&node.task.description) {
                Some(snippet) => snippet,
                None if title_matched => start_of(&node.task.description),
                None => continue,
            };
            hits.push(Found {
                updated: node.updated.clone(),
                task: node.task.clone(),
                snippet,
                title_matched,
            });
        }
        hits.sort_by(|a, b| {
            (b.title_matched.cmp(&a.title_matched))
                .then_with(|| b.updated.cmp(&a.updated))
                .then_with(|| a.task.id.cmp(&b.task.id))
        });
        Ok(hits)
    }

    /// The Open Tasks carrying every one of `tags` (exactly, not `tag/sub`),
    /// newest `updated` first, as `search` gives them, with no match marked.
    pub fn tagged(&self, tags: &[String]) -> io::Result<Vec<Found>> {
        let mut hits: Vec<_> = (self.shown()?.values())
            .filter(|node| tags.iter().all(|t| node.task.tags.contains(t)))
            .map(|node| Found {
                updated: node.updated.clone(),
                snippet: start_of(&node.task.description),
                task: node.task.clone(),
                title_matched: false,
            })
            .collect();
        hits.sort_by(|a, b| (b.updated.cmp(&a.updated)).then_with(|| a.task.id.cmp(&b.task.id)));
        Ok(hits)
    }

    /// The direct Subtasks of the Open Task `parent`, as
    /// `rows` shows them, in their
    /// Subtask order. Empty for a Task that has none or isn't there.
    pub fn subtasks(&self, parent: &str) -> io::Result<Vec<Row>> {
        let nodes = self.shown()?;
        Ok(rows_of(&nodes, subtask_order(&nodes, parent)))
    }

    /// Every Task as the lists show it: repaired, without the pending Closes,
    /// and Blockers resolved.
    fn shown(&self) -> io::Result<Arc<Nodes>> {
        let loaded = self.loaded()?;
        let pending = self.pending();
        if pending.is_empty() {
            return Ok(loaded.shown.clone());
        }
        let mut nodes = Nodes::clone(&loaded.nodes);
        for id in pending.iter() {
            nodes.remove(id.as_str());
        }
        resolve_blockers(&mut nodes);
        Ok(Arc::new(nodes))
    }

    /// Every Task in the folder, repaired. Only `<id>.md` is the Task `id`: a
    /// copy under another name (`<id> 1.md`) would shadow it.
    fn load(&self) -> io::Result<Arc<Nodes>> {
        Ok(self.loaded()?.nodes.clone())
    }

    /// The Tasks as their files are now. Their Tags missing from the Tags file
    /// are added back (ADR-0023).
    fn loaded(&self) -> io::Result<Arc<Loaded>> {
        let loaded = self.read.view()?;
        self.tags.remember(loaded.tags.iter().cloned())?;
        Ok(loaded)
    }

    fn path(&self, id: &ItemId) -> PathBuf {
        self.root.join(format!("{id}.md"))
    }

    /// Writes `<id>.md` whole and adds its Tags to the Tags. Unless told to
    /// overwrite, fails with `AlreadyExists` rather than replacing a Task.
    fn write(&self, id: &ItemId, file: &Document, overwrite: Overwrite) -> io::Result<()> {
        let path = self.path(id);
        if overwrite == Overwrite::No && self.files.exists(&path) {
            return Err(io::ErrorKind::AlreadyExists.into());
        }
        self.files.write(&path, &file.render())?;
        self.tags.remember(tags_of(file))
    }
}

/// Seconds since 1970 of a `created` as `iso8601` writes it; none for any
/// other text.
fn created_seconds(created: &str) -> Option<i64> {
    let (date, time) = created.strip_suffix('Z')?.split_once('T')?;
    let day = Due::parse(date)?.date;
    let mut parts = time.split(':').map(|part| part.parse::<i64>().ok());
    let (hour, minute, second) = (parts.next()??, parts.next()??, parts.next()??);
    Some(day.epoch_days() * 86_400 + hour * 3600 + minute * 60 + second)
}

#[derive(PartialEq, Eq)]
enum Overwrite {
    Yes,
    No,
}

#[derive(Debug, Clone)]
pub(crate) struct Node {
    pub(crate) task: Task,
    /// When it was created (ISO 8601 UTC); `None` only until `load` gives it one.
    pub(crate) created: Option<String>,
    /// When it last changed (ISO 8601 UTC); empty if the file says nothing.
    pub(crate) updated: String,
    /// Its fractional key in its Subtask order; `None` for a Task that has
    /// none (a top-level one, or a Subtask another tool wrote), which follows
    /// the keyed siblings.
    pub(crate) subtask_position: Option<f64>,
    /// The IDs the file lists, whether or not such a Task exists.
    blocked_by: Vec<String>,
}

/// Tasks by ID, shared with the cache of the files until one is changed.
type Nodes = HashMap<String, Arc<Node>>;

/// What the store makes of the Task files, until one changes.
#[derive(Debug)]
struct Loaded {
    /// Every Task, repaired.
    nodes: Arc<Nodes>,
    /// `nodes` with their Blockers resolved.
    shown: Arc<Nodes>,
    /// The Tags the Tasks carry.
    tags: BTreeSet<String>,
}

impl Loaded {
    fn of(read: Vec<Arc<Node>>) -> Self {
        let tags = (read.iter())
            .flat_map(|node| node.task.tags.iter().cloned())
            .collect();
        let mut nodes: Nodes = (read.into_iter())
            .map(|node| (node.task.id.clone(), node))
            .collect();
        repair(&mut nodes);
        let mut shown = nodes.clone();
        resolve_blockers(&mut shown);
        Self {
            nodes: Arc::new(nodes),
            shown: Arc::new(shown),
            tags,
        }
    }
}

/// The Task in the file `<stem>.md` holding `text`, if it is one and is named
/// by its id.
fn read_node(stem: &str, text: &str) -> Option<Node> {
    (Document::parse(text).as_ref())
        .and_then(node_of)
        .filter(|node| node.task.id == stem)
}

/// The Task a file describes; `None` for a malformed one.
fn node_of(file: &Document) -> Option<Node> {
    let tags = tags_of(file);
    let task = Task {
        id: file.scalar("id")?.to_owned(),
        title: file.scalar("title")?.to_owned(),
        due: due_of(file),
        priority: priority_of(file),
        description: file.body.trim().to_owned(),
        tags,
        parent: file
            .scalar("parent")
            .filter(|p| !p.is_empty())
            .map(str::to_owned),
        blocked: false,
        blocked_by: Vec::new(),
    };
    Some(Node {
        task,
        created: file.scalar(CREATED).map(str::to_owned),
        updated: file.scalar("updated").unwrap_or_default().to_owned(),
        subtask_position: (file.scalar(SUBTASK_POSITION))
            .and_then(|p| p.parse().ok())
            .filter(|p: &f64| p.is_finite()),
        blocked_by: blockers_of(file),
    })
}

/// Whether `file` is a Task.
pub(crate) fn is_task(file: &Document) -> bool {
    node_of(file).is_some()
}

/// The Task a file describes; `None` for a malformed one.
fn task_of(file: &Document) -> Option<Task> {
    node_of(file).map(|n| n.task)
}

/// Fixes what no Device allowed but Sync can leave (ADR-0021): a Task whose
/// Parent is missing becomes top-level, and a Parent cycle is cut at the
/// smallest Item ID.
fn repair(nodes: &mut Nodes) {
    let orphans: Vec<String> = nodes
        .values()
        .filter(|n| (n.task.parent.as_ref()).is_some_and(|parent| !nodes.contains_key(parent)))
        .map(|n| n.task.id.clone())
        .collect();
    for id in orphans {
        make_top_level(nodes, &id);
    }

    let mut ids: Vec<String> = nodes.keys().cloned().collect();
    ids.sort();
    for start in ids {
        let mut seen = vec![start];
        while let Some(parent) = nodes[&seen[seen.len() - 1]].task.parent.clone() {
            if let Some(at) = seen.iter().position(|s| *s == parent) {
                let smallest = seen[at..].iter().min().cloned().unwrap_or_default();
                make_top_level(nodes, &smallest);
                break;
            }
            seen.push(parent);
        }
    }
}

fn make_top_level(nodes: &mut Nodes, id: &str) {
    if let Some(node) = nodes.get_mut(id) {
        Arc::make_mut(node).task.parent = None;
    }
}

/// Fills `blocked` and `blocked_by` of every Task. A Blocked by pointing at a
/// missing Task is left out. Loops need no repair: each Task looks only at the
/// Tasks it is Blocked by.
fn resolve_blockers(nodes: &mut Nodes) {
    let resolved: Vec<(String, Vec<Blocker>)> = (nodes.values())
        .filter(|node| !node.blocked_by.is_empty())
        .map(|node| {
            let blockers = (node.blocked_by.iter())
                .filter_map(|id| nodes.get(id))
                .map(|blocker| Blocker {
                    id: blocker.task.id.clone(),
                    title: blocker.task.title.clone(),
                });
            (node.task.id.clone(), blockers.collect())
        })
        .collect();
    for (id, blockers) in resolved {
        if let Some(node) = nodes.get_mut(&id) {
            let task = &mut Arc::make_mut(node).task;
            task.blocked = !blockers.is_empty();
            task.blocked_by = blockers;
        }
    }
}

/// Why the Task `id` can't be Blocked by the Task `blocker`, if so.
fn blocker_refusal(nodes: &Nodes, id: &str, blocker: &str) -> Option<Error> {
    let parent_of = |id: &str| nodes.get(id).and_then(|n| n.task.parent.as_deref());
    if id == blocker {
        Some(Error::BlockedByItself)
    } else if parent_of(id) == Some(blocker) {
        Some(Error::BlockedByParent)
    } else if parent_of(blocker) == Some(id) {
        Some(Error::BlockedBySubtask)
    } else if waits_for(nodes, blocker, id) {
        Some(Error::BlockedByLoop)
    } else {
        None
    }
}

/// Whether `from` is Blocked by `target`, directly or through other Tasks.
/// Ends on loops Sync left that don't pass `target`.
fn waits_for(nodes: &Nodes, from: &str, target: &str) -> bool {
    let mut seen = HashSet::from([from]);
    let mut todo = vec![from];
    while let Some(current) = todo.pop() {
        let Some(node) = nodes.get(current) else {
            continue;
        };
        for next in &node.blocked_by {
            if next == target {
                return true;
            }
            if seen.insert(next) {
                todo.push(next);
            }
        }
    }
    false
}

/// `root`, then its Subtasks at any depth.
fn open_subtree(nodes: &Nodes, root: &str) -> Vec<ItemId> {
    let mut ids = vec![root.to_owned()];
    let mut next = 0;
    while next < ids.len() {
        let parent = ids[next].clone();
        next += 1;
        ids.extend(
            (nodes.values())
                .filter(|n| n.task.parent.as_deref() == Some(&parent))
                .map(|n| n.task.id.clone()),
        );
    }
    ids.iter().filter_map(|id| ItemId::parse(id)).collect()
}

/// The direct Subtasks of `parent` in their Subtask order: by key, those
/// without one last, then by Item ID.
fn subtask_order<'a>(nodes: &'a Nodes, parent: &str) -> Vec<&'a Node> {
    let mut found: Vec<&Node> = (nodes.values().map(Arc::as_ref))
        .filter(|n| n.task.parent.as_deref() == Some(parent))
        .collect();
    found.sort_by(|a, b| by_subtask_order(a, b));
    found
}

fn by_subtask_order(a: &Node, b: &Node) -> Ordering {
    let key = |n: &Node| n.subtask_position.unwrap_or(f64::INFINITY);
    compare_positions(key(a), key(b)).then_with(|| a.task.id.cmp(&b.task.id))
}

/// `list` with the rows the Subtasks of each Parent take refilled with them in
/// their Subtask order; no other row moves. This is how a Filter, which
/// decides the rows, keeps the one Subtask order.
pub(super) fn in_subtask_order(mut list: Vec<&Node>) -> Vec<&Node> {
    let mut rows: HashMap<&str, Vec<usize>> = HashMap::new();
    for (at, node) in list.iter().enumerate() {
        if let Some(parent) = node.task.parent.as_deref() {
            rows.entry(parent).or_default().push(at);
        }
    }
    for rows in rows.into_values() {
        let mut siblings: Vec<&Node> = rows.iter().map(|&at| list[at]).collect();
        siblings.sort_by(|a, b| by_subtask_order(a, b));
        for (at, node) in rows.into_iter().zip(siblings) {
            list[at] = node;
        }
    }
    list
}

/// Where the Subtask `place_subtask` places goes among its siblings.
enum Anchor<'a> {
    End,
    Before(&'a str),
    After(&'a str),
}

/// `found` as Rows, with the markers counted over all `nodes`.
fn rows_of(nodes: &Nodes, found: Vec<&Node>) -> Vec<Row> {
    let counts = open_subtask_counts(nodes);
    found
        .into_iter()
        .map(|node| {
            let task = &node.task;
            let open_subtasks = counts.get(task.id.as_str()).copied().unwrap_or_default();
            Row {
                task: task.clone(),
                parent_title: (task.parent.as_ref())
                    .and_then(|p| nodes.get(p))
                    .map(|p| p.task.title.clone()),
                open_subtasks,
            }
        })
        .collect()
}

/// The key after the last of `keys`.
fn end_key(keys: &[f64]) -> f64 {
    keys.last().map_or(1.0, |k| k + 1.0)
}

/// A new fractional key for an entry, and the entries that had to move for
/// it, each by its index with its new key.
struct Placement {
    position: f64,
    shifted: Vec<(usize, f64)>,
}

/// The `Placement` that puts an entry at index `at` of the ascending `keys`
/// of a list (without the entry): of Filters, or of the Tasks in one Filter.
/// Usually only the entry gets a key, between its neighbours'. Where they
/// share one there is no key between them, so the entries of that run from
/// `at` on move up, spread below the next key, ahead of which the entry goes.
fn place(keys: &[f64], at: usize) -> Placement {
    let alone = |position| Placement {
        position,
        shifted: Vec::new(),
    };
    let Some(&next) = keys.get(at) else {
        return alone(end_key(keys));
    };
    let Some(prev) = at.checked_sub(1).map(|prev| keys[prev]) else {
        return alone(next - 1.0);
    };
    if prev < next {
        return alone(f64::midpoint(prev, next));
    }
    let run = keys[at..].iter().take_while(|&&k| k == next).count();
    let high = keys.get(at + run).map_or(prev + 1.0, |&k| k);
    let step = (high - prev) / (run + 2) as f64;
    Placement {
        position: prev + step,
        shifted: (0..run)
            .map(|n| (at + n, prev + step * (n + 2) as f64))
            .collect(),
    }
}

/// `place` for entries that may not have a usable run of keys: where one has
/// no key, or they are out of order (a Filter refilled with Subtasks), every
/// entry is numbered anew, 1, 2, 3 ... with the new one at index `at`.
fn place_among(keys: &[Option<f64>], at: usize) -> Placement {
    let ascending: Option<Vec<f64>> = keys.iter().copied().collect();
    match ascending.filter(|k| k.is_sorted()) {
        Some(keys) => place(&keys, at),
        None => Placement {
            position: (at + 1) as f64,
            shifted: (0..keys.len())
                .map(|i| (i, (i + 1 + usize::from(i >= at)) as f64))
                .collect(),
        },
    }
}

/// Fractional keys in order; one that is no number ties.
fn compare_positions(a: f64, b: f64) -> Ordering {
    a.partial_cmp(&b).unwrap_or(Ordering::Equal)
}

/// What a Parent's marker shows, by Parent ID: how many of its direct
/// Subtasks are still Open.
fn open_subtask_counts(nodes: &Nodes) -> HashMap<&str, u32> {
    let mut counts = HashMap::new();
    for node in nodes.values() {
        if let Some(parent) = node.task.parent.as_deref() {
            *counts.entry(parent).or_default() += 1;
        }
    }
    counts
}

/// The valid Tags in a file; others, which only other tools could have
/// written, are ignored.
fn tags_of(file: &Document) -> Vec<String> {
    let tags = file.list("tags").unwrap_or_default();
    tags.iter().filter(|t| tag::is_valid(t)).cloned().collect()
}

/// The IDs a file is Blocked by, whether or not such Tasks exist.
fn blockers_of(file: &Document) -> Vec<String> {
    file.list(BLOCKED_BY).unwrap_or_default().to_vec()
}

fn priority_of(file: &Document) -> u8 {
    (file.scalar("priority"))
        .and_then(|p| p.parse().ok())
        .filter(|p| (1..=4).contains(p))
        .unwrap_or(DEFAULT_PRIORITY)
}

fn set_description(file: &mut Document, description: &str) {
    file.body = match description.trim() {
        "" => String::new(),
        text => format!("{text}\n"),
    };
}

fn due_of(file: &Document) -> Option<Due> {
    file.scalar(DUE).and_then(Due::parse)
}

fn set_due(file: &mut Document, due: Option<Due>) {
    match due {
        Some(due) => file.set_scalar(DUE, due.to_string()),
        None => file.remove(DUE),
    }
}

/// An empty list is no property at all.
fn set_list(file: &mut Document, key: &str, items: Vec<String>) {
    if items.is_empty() {
        file.remove(key);
    } else {
        file.set(key, Value::List(items));
    }
}

/// `items`, each once, in the order given.
fn distinct<'a>(items: impl Iterator<Item = &'a String>) -> Vec<String> {
    let mut unique: Vec<String> = Vec::new();
    for item in items {
        if !unique.contains(item) {
            unique.push(item.clone());
        }
    }
    unique
}

fn checked_title(title: &str) -> Result<String, Error> {
    let title = one_line(title);
    if title.is_empty() {
        Err(Error::EmptyTitle)
    } else {
        Ok(title)
    }
}

fn one_line(title: &str) -> String {
    title
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Shorthands for this crate's tests.
#[cfg(test)]
impl Tasks {
    fn add(
        &self,
        title: &str,
        priority: u8,
        tags: &[String],
        due: Option<Due>,
    ) -> Result<Task, Error> {
        self.create(NewTask {
            priority,
            tags: tags.to_vec(),
            due,
            ..NewTask::titled(title)
        })
    }

    fn add_subtask(
        &self,
        parent: &str,
        title: &str,
        priority: u8,
        tags: &[String],
        due: Option<Due>,
    ) -> Result<Task, Error> {
        let parent = Some(parent.to_owned());
        self.create(NewTask {
            priority,
            tags: tags.to_vec(),
            due,
            parent,
            ..NewTask::titled(title)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    /// A fresh, empty folder that removes itself.
    pub(super) struct Scratch(pub(super) PathBuf);

    impl Scratch {
        pub(super) fn new() -> Self {
            let mut entropy = Entropy::from_system();
            let dir =
                std::env::temp_dir().join(format!("penta-tasks-{}", ItemId::new(&mut entropy)));
            Self(dir.join("Tasks"))
        }

        pub(super) fn store(&self) -> Tasks {
            Tasks::open(&self.0).unwrap()
        }

        fn tags_file(&self) -> PathBuf {
            self.0.parent().unwrap().join(Tags::FILE)
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            drop(fs::remove_dir_all(self.0.parent().unwrap()));
        }
    }

    #[test]
    fn setting_one_property_leaves_the_others_and_the_same_value_writes_nothing() {
        let scratch = Scratch::new();
        let tasks = scratch.store();
        let new = NewTask {
            description: "text".into(),
            tags: vec!["work".into()],
            ..NewTask::titled("A")
        };
        let id = tasks.create(new).unwrap().id;
        let set = tasks.set_priority(&id, 2).unwrap();
        assert_eq!((set.priority, set.description.as_str()), (2, "text"));
        assert_eq!((set.title.as_str(), set.tags.len()), ("A", 1));

        // A file another tool wrote without a Priority is P4 already.
        let path = scratch.0.join(format!("{id}.md"));
        let text = fs::read_to_string(&path).unwrap();
        fs::write(&path, text.replace("priority: 2\n", "")).unwrap();
        let bytes = fs::read(&path).unwrap();
        tasks.set_priority(&id, 4).unwrap();
        assert_eq!(fs::read(&path).unwrap(), bytes);
    }

    #[test]
    fn a_toggled_tag_is_added_last_or_removed() {
        let scratch = Scratch::new();
        let tasks = scratch.store();
        let id = tasks.add("A", 4, &["work".into()], None).unwrap().id;
        assert_eq!(
            tasks.toggle_tag(&id, "home").unwrap().tags,
            ["work", "home"]
        );
        assert_eq!(tasks.toggle_tag(&id, "work").unwrap().tags, ["home"]);
        assert!(tasks.tags().contains("work"));
        assert!(matches!(
            tasks.toggle_tag(&id, "No"),
            Err(Error::InvalidTag)
        ));
    }

    #[test]
    fn a_row_is_the_task_as_the_lists_show_it_until_it_is_closed() {
        let scratch = Scratch::new();
        let tasks = scratch.store();
        let parent = tasks.add("P", 4, &[], None).unwrap().id;
        let sub = tasks.add_subtask(&parent, "S", 4, &[], None).unwrap().id;
        assert_eq!(tasks.row(&parent).unwrap().unwrap().open_subtasks, 1);
        let row = tasks.row(&sub).unwrap().unwrap();
        assert_eq!(row.parent_title.as_deref(), Some("P"));
        tasks.close(&sub).unwrap();
        assert_eq!(tasks.row(&sub).unwrap(), None);
        assert_eq!(tasks.row("unknown").unwrap(), None);
    }

    #[test]
    fn make_top_level_frees_a_subtask() {
        let scratch = Scratch::new();
        let tasks = scratch.store();
        let parent = tasks.add("P", 4, &[], None).unwrap();
        let sub = tasks.add_subtask(&parent.id, "S", 4, &[], None).unwrap();
        assert_eq!(tasks.make_top_level(&sub.id).unwrap().parent, None);
        assert_eq!(tasks.subtasks(&parent.id).unwrap(), []);
    }

    #[test]
    fn replace_markdown_takes_the_same_text_as_no_change_and_refuses_the_rest() {
        let scratch = Scratch::new();
        let tasks = scratch.store();
        let task = tasks.add("A", 4, &[], None).unwrap();
        let text = tasks.markdown(&task.id).unwrap();
        let path = scratch.0.join(format!("{}.md", task.id));
        let bytes = fs::read(&path).unwrap();
        tasks.replace_markdown(&task.id, &text).unwrap();
        assert_eq!(fs::read(&path).unwrap(), bytes);

        let new = tasks
            .replace_markdown(&task.id, &text.replace("title: A", "title: B"))
            .unwrap();
        assert_eq!(new.title, "B");
        let text = tasks.markdown(&task.id).unwrap();
        let other = text.replace(&task.id, "0000000000ab");
        assert!(matches!(
            tasks.replace_markdown(&task.id, &other),
            Err(Error::IdChanged)
        ));
        assert!(matches!(
            tasks.replace_markdown(&task.id, "words"),
            Err(Error::NotATask)
        ));
        assert_eq!(tasks.markdown(&task.id).unwrap(), text);
    }

    #[test]
    fn replace_markdown_checks_new_blockers_against_the_new_parent() {
        let scratch = Scratch::new();
        let tasks = scratch.store();
        let parent = tasks.add("P", 4, &[], None).unwrap();
        let task = tasks.add("A", 4, &[], None).unwrap();
        let text = tasks.markdown(&task.id).unwrap();
        let under = format!("---\nparent: {0}\nblocked-by:\n  - {0}\n", parent.id);
        let text_under = text.replacen("---\n", &under, 1);
        assert!(matches!(
            tasks.replace_markdown(&task.id, &text_under),
            Err(Error::BlockedByParent)
        ));
        assert_eq!(tasks.markdown(&task.id).unwrap(), text);
    }

    #[test]
    fn replace_markdown_puts_a_task_last_under_its_new_parent() {
        let scratch = Scratch::new();
        let tasks = scratch.store();
        let p = tasks.add("P", 4, &[], None).unwrap();
        let q = tasks.add("Q", 4, &[], None).unwrap();
        // Older than First, with the same key under Q as First's under P.
        let a = tasks.add_subtask(&q.id, "A", 4, &[], None).unwrap();
        let first = tasks.add_subtask(&p.id, "First", 4, &[], None).unwrap();
        let text = tasks.markdown(&a.id).unwrap();
        let moved = text.replace(&format!("parent: {}", q.id), &format!("parent: {}", p.id));
        tasks.replace_markdown(&a.id, &moved).unwrap();
        let order: Vec<String> = (tasks.subtasks(&p.id).unwrap().into_iter())
            .map(|r| r.task.id)
            .collect();
        assert_eq!(order, [first.id.clone(), a.id.clone()]);

        let text = tasks.markdown(&a.id).unwrap();
        let top = text.replace(&format!("parent: {}\n", p.id), "");
        tasks.replace_markdown(&a.id, &top).unwrap();
        assert!(!tasks.markdown(&a.id).unwrap().contains(SUBTASK_POSITION));
    }

    /// The Tasks of a list, as `rows` lists them.
    fn list_of(tasks: &Tasks) -> Vec<Task> {
        let rows = tasks.rows().unwrap();
        rows.into_iter().map(|r| r.task).collect()
    }

    fn titles(tasks: &Tasks) -> Vec<String> {
        list_of(tasks).into_iter().map(|t| t.title).collect()
    }

    #[test]
    fn search_finds_title_and_description_ignoring_case_and_accents_anywhere_in_a_word() {
        let dir = Scratch::new();
        let tasks = dir.store();
        let a = tasks.add("Plan Café menu", 4, &[], None).unwrap();
        let b = tasks.add("Groceries", 4, &[], None).unwrap();
        tasks
            .edit(&b.id, "Groceries", "Buy REPORTS paper", 4, &[], None)
            .unwrap();
        tasks.add("Unrelated", 4, &[], None).unwrap();
        let ids = |q: &str| -> Vec<String> {
            tasks
                .search(q)
                .unwrap()
                .into_iter()
                .map(|f| f.task.id)
                .collect()
        };
        assert_eq!(ids("cafe"), [a.id]);
        assert_eq!(ids("port"), [b.id]);
        assert!(ids("  ").is_empty());
        assert!(ids("zzz").is_empty());
    }

    #[test]
    fn search_finds_a_title_by_its_link_text_not_its_address() {
        let dir = Scratch::new();
        let tasks = dir.store();
        tasks
            .add("Read [the docs](https://x.y/page)", 4, &[], None)
            .unwrap();
        let matched = |q: &str| {
            tasks
                .search(q)
                .unwrap()
                .iter()
                .filter(|f| f.title_matched)
                .count()
        };
        assert_eq!((matched("docs"), matched("x.y")), (1, 0));
    }

    #[test]
    fn search_lists_title_matches_before_description_matches() {
        let dir = Scratch::new();
        let tasks = dir.store();
        let body = tasks.add("Other", 4, &[], None).unwrap();
        tasks
            .edit(&body.id, "Other", "the tea is cold", 4, &[], None)
            .unwrap();
        let title = tasks.add("Tea time", 4, &[], None).unwrap();
        let found = tasks.search("tea").unwrap();
        let order: Vec<_> = found
            .iter()
            .map(|f| (f.task.id.clone(), f.title_matched))
            .collect();
        assert_eq!(order, [(title.id, true), (body.id, false)]);
        assert_eq!(found[1].snippet.text, "the tea is cold");
        assert_eq!(found[1].snippet.matched, 4..7);
        assert!(found[0].snippet.matched.is_empty());
    }

    #[test]
    fn tagged_lists_open_tasks_carrying_every_tag() {
        let dir = Scratch::new();
        let tasks = dir.store();
        let both = tasks
            .add("Both", 4, &tag_names(&["work", "home"]), None)
            .unwrap();
        tasks.add("One", 4, &tag_names(&["work"]), None).unwrap();
        let closed = tasks
            .add("Closed", 4, &tag_names(&["work", "home"]), None)
            .unwrap();
        tasks.close(&closed.id).unwrap();
        let found = tasks.tagged(&tag_names(&["home", "work"])).unwrap();
        let ids: Vec<_> = found.iter().map(|f| f.task.id.clone()).collect();
        assert_eq!(ids, [both.id]);
    }

    #[test]
    fn search_skips_closed_tasks() {
        let dir = Scratch::new();
        let tasks = dir.store();
        let task = tasks.add("Tea time", 4, &[], None).unwrap();
        tasks.close(&task.id).unwrap();
        assert!(tasks.search("tea").unwrap().is_empty());
    }

    #[test]
    fn a_new_task_with_the_tag_backlog_is_listed_like_any_other() {
        let dir = Scratch::new();
        let tasks = dir.store();
        tasks.add("Buy milk", 4, &[], None).unwrap();
        tasks
            .add("Learn Rust", 4, &tag_names(&["backlog"]), None)
            .unwrap();
        assert_eq!(titles(&tasks), ["Buy milk", "Learn Rust"]);
    }

    #[test]
    fn tasks_are_listed_in_the_order_they_were_created() {
        let dir = Scratch::new();
        let tasks = dir.store();
        for title in ["one", "two", "three"] {
            tasks.add(title, 4, &[], None).unwrap();
        }
        assert_eq!(titles(&tasks), ["one", "two", "three"]);
    }

    #[test]
    fn a_task_created_by_a_later_store_is_listed_after_the_earlier_ones() {
        let dir = Scratch::new();
        for title in ["one", "two", "three"] {
            dir.store().add(title, 4, &[], None).unwrap();
        }
        assert_eq!(titles(&dir.store()), ["one", "two", "three"]);
    }

    #[test]
    fn a_created_far_ahead_or_unreadable_does_not_hold_up_a_new_task() {
        let dir = Scratch::new();
        let tasks = dir.store();
        let ahead = tasks.add("ahead", 4, &[], None).unwrap();
        let odd = tasks.add("odd", 4, &[], None).unwrap();
        for (task, created) in [(&ahead, "2999-01-01T00:00:00Z"), (&odd, "soon")] {
            let path = dir.0.join(format!("{}.md", task.id));
            let text = fs::read_to_string(&path).unwrap();
            let old = created_of(&dir, &task.id).unwrap();
            fs::write(&path, text.replace(&old, created)).unwrap();
        }
        let next = tasks.add("next", 4, &[], None).unwrap();
        assert_eq!(
            created_of(&dir, &next.id).as_deref(),
            Some("2999-01-01T00:00:01Z")
        );
    }

    #[test]
    fn a_new_task_has_priority_4() {
        let dir = Scratch::new();
        let task = dir.store().add("x", 4, &[], None).unwrap();
        assert_eq!(task.priority, 4);
    }

    fn tag_names(tags: &[&str]) -> Vec<String> {
        tags.iter().map(|t| (*t).to_owned()).collect()
    }

    #[test]
    fn a_task_is_created_with_its_priority_and_tags_in_one_write() {
        let dir = Scratch::new();
        let tasks = dir.store();
        let tags = tag_names(&["bug", "work", "bug"]);
        let task = tasks.add("Fix login", 1, &tags, None).unwrap();
        assert_eq!(
            (task.priority, task.tags.clone()),
            (1, tag_names(&["bug", "work"]))
        );
        assert_eq!(list_of(&tasks), std::slice::from_ref(&task));
        let text = file_of(&dir, &task);
        assert!(
            text.contains("priority: 1") && text.contains("tags:"),
            "{text}"
        );
    }

    #[test]
    fn the_tags_of_a_new_task_join_the_tags_file() {
        let dir = Scratch::new();
        let tasks = dir.store();
        tasks
            .add("a", 4, &tag_names(&["new", "work"]), None)
            .unwrap();
        let known: Vec<_> = tasks.tags().list().into_iter().map(|e| e.name).collect();
        assert_eq!(known, ["new", "work"]);
    }

    #[test]
    fn an_invalid_tag_or_an_empty_title_creates_nothing() {
        let dir = Scratch::new();
        let tasks = dir.store();
        let bad = tag_names(&["ok", "Bad"]);
        assert!(matches!(
            tasks.add("a", 4, &bad, None),
            Err(Error::InvalidTag)
        ));
        assert!(matches!(
            tasks.add(" ", 1, &[], None),
            Err(Error::EmptyTitle)
        ));
        assert!(titles(&tasks).is_empty());
        assert!(tasks.tags().list().is_empty());
    }

    #[test]
    fn a_priority_outside_1_to_4_is_clamped_on_create() {
        let dir = Scratch::new();
        let tasks = dir.store();
        assert_eq!(tasks.add("a", 0, &[], None).unwrap().priority, 1);
        assert_eq!(tasks.add("b", 9, &[], None).unwrap().priority, 4);
    }

    #[test]
    fn a_subtask_is_created_with_its_priority_and_tags() {
        let dir = Scratch::new();
        let tasks = dir.store();
        let parent = tasks.add("p", 4, &tag_names(&["work"]), None).unwrap();
        let sub = tasks
            .add_subtask(&parent.id, "s", 2, &tag_names(&["home"]), None)
            .unwrap();
        assert_eq!(sub.priority, 2);
        assert_eq!(sub.tags, tag_names(&["work", "home"]));
        assert!(tasks.tags().contains("home"));
    }

    #[test]
    fn a_subtask_starts_with_its_parents_tags_and_keeps_its_own_afterwards() {
        let dir = Scratch::new();
        let tasks = dir.store();
        let parent = tasks
            .add("p", 4, &tag_names(&["work", "backlog"]), None)
            .unwrap();
        let sub = tasks.add_subtask(&parent.id, "s", 4, &[], None).unwrap();
        assert_eq!(sub.tags, tag_names(&["work", "backlog"]));
        tasks.add_tag(&parent.id, "home").unwrap();
        tasks.remove_tag(&parent.id, "work").unwrap();
        let subtasks = tasks.subtasks(&parent.id).unwrap();
        assert_eq!(subtasks[0].task.tags, tag_names(&["work", "backlog"]));
    }

    #[test]
    fn an_empty_or_blank_title_is_refused() {
        let dir = Scratch::new();
        let tasks = dir.store();
        for title in ["", "   ", "\n\t \n"] {
            assert!(matches!(
                tasks.add(title, 4, &[], None),
                Err(Error::EmptyTitle)
            ));
        }
        assert!(titles(&tasks).is_empty());
    }

    #[test]
    fn the_title_is_trimmed_and_kept_to_one_line() {
        let dir = Scratch::new();
        let task = dir
            .store()
            .add("  Buy\n  milk \r\n\n and eggs ", 4, &[], None)
            .unwrap();
        assert_eq!(task.title, "Buy milk and eggs");
    }

    #[test]
    fn a_task_is_a_markdown_file_named_by_its_id_with_front_matter() {
        let dir = Scratch::new();
        let task = dir
            .store()
            .add("Buy: milk", 4, &tag_names(&["backlog"]), None)
            .unwrap();
        let text = fs::read_to_string(dir.0.join(format!("{}.md", task.id))).unwrap();
        let file = Document::parse(&text).unwrap();
        assert_eq!(file.scalar("id"), Some(task.id.as_str()));
        assert_eq!(file.scalar("title"), Some("Buy: milk"));
        assert_eq!(file.scalar("priority"), Some("4"));
        assert_eq!(file.list("tags"), Some(&["backlog".to_owned()][..]));
        assert!(
            ["state", "position", "order"]
                .iter()
                .all(|k| file.scalar(k).is_none())
        );
        assert!(file.scalar("created").is_some());
        let updated = file.scalar("updated").unwrap();
        assert!(updated.len() == 20 && updated.ends_with('Z'), "{updated}");
    }

    #[test]
    fn tasks_persist_across_opens() {
        let dir = Scratch::new();
        dir.store().add("kept", 4, &[], None).unwrap();
        assert_eq!(titles(&dir.store()), ["kept"]);
    }

    fn edit_fixture(dir: &Scratch) -> (Tasks, Task) {
        let tasks = dir.store();
        let task = tasks.add("Buy milk", 4, &[], None).unwrap();
        (tasks, task)
    }

    #[test]
    fn editing_sets_title_description_and_priority() {
        let dir = Scratch::new();
        let (tasks, task) = edit_fixture(&dir);
        let edited = tasks
            .edit(&task.id, " Buy oat milk ", "Two\nlitres", 1, &[], None)
            .unwrap();
        assert_eq!(edited.title, "Buy oat milk");
        assert_eq!(edited.description, "Two\nlitres");
        assert_eq!(edited.priority, 1);
        assert_eq!(list_of(&tasks), [edited]);
    }

    #[test]
    fn editing_sets_tags_exactly_in_one_write() {
        let dir = Scratch::new();
        let tasks = dir.store();
        let task = tagged(&tasks, &["a", "b", "c"]);
        let set = tag_names(&["new/d", "c", "a"]);
        let edited = tasks.edit(&task.id, "n", "", 2, &set, None).unwrap();
        assert_eq!((edited.title.as_str(), edited.priority), ("n", 2));
        assert_eq!(edited.tags, ["a", "c", "new/d"]);
        assert!(known(&tasks, "new").contains(&"new/d".to_owned()));
        assert_eq!(known(&tasks, "b"), ["b"]); // removed, still known
        let file = fs::read_to_string(dir.0.join(format!("{}.md", task.id))).unwrap();
        assert_eq!(
            Document::parse(&file).unwrap().list(TAGS).unwrap(),
            ["a", "c", "new/d"]
        );
    }

    #[test]
    fn editing_with_an_invalid_tag_changes_nothing() {
        let dir = Scratch::new();
        let (tasks, task) = edit_fixture(&dir);
        let add = ["ok".to_owned(), "Bad".to_owned()];
        assert!(matches!(
            tasks.edit(&task.id, "n", "", 1, &add, None),
            Err(Error::InvalidTag)
        ));
        assert_eq!(list_of(&tasks), [task]);
        assert!(known(&tasks, "ok").is_empty());
    }

    #[test]
    fn editing_to_an_empty_title_keeps_the_saved_one_and_saves_the_rest() {
        let dir = Scratch::new();
        let (tasks, task) = edit_fixture(&dir);
        let edited = tasks.edit(&task.id, "  ", "x", 1, &[], None).unwrap();
        assert_eq!(
            (
                edited.title.as_str(),
                edited.description.as_str(),
                edited.priority
            ),
            ("Buy milk", "x", 1)
        );
    }

    #[test]
    fn editing_an_unknown_task_fails() {
        let dir = Scratch::new();
        let (tasks, _) = edit_fixture(&dir);
        for id in ["abcdefgh", "../x"] {
            assert!(matches!(
                tasks.edit(id, "t", "", 4, &[], None),
                Err(Error::Io(e)) if e.kind() == io::ErrorKind::NotFound
            ));
        }
    }

    #[test]
    fn editing_clamps_the_priority() {
        let dir = Scratch::new();
        let (tasks, task) = edit_fixture(&dir);
        assert_eq!(
            tasks
                .edit(&task.id, "t", "", 0, &[], None)
                .unwrap()
                .priority,
            1
        );
        assert_eq!(
            tasks
                .edit(&task.id, "t", "", 9, &[], None)
                .unwrap()
                .priority,
            4
        );
    }

    #[test]
    fn the_description_is_the_files_body() {
        let dir = Scratch::new();
        let (tasks, task) = edit_fixture(&dir);
        tasks
            .edit(&task.id, "t", "  details  ", 4, &[], None)
            .unwrap();
        let text = fs::read_to_string(dir.0.join(format!("{}.md", task.id))).unwrap();
        assert!(text.ends_with("---\ndetails\n"), "{text}");
        tasks.edit(&task.id, "t", "", 4, &[], None).unwrap();
        let text = fs::read_to_string(dir.0.join(format!("{}.md", task.id))).unwrap();
        assert!(text.ends_with("---\n"), "{text}");
    }

    #[test]
    fn editing_keeps_unknown_properties_and_bumps_updated() {
        let dir = Scratch::new();
        let (tasks, task) = edit_fixture(&dir);
        let path = dir.0.join(format!("{}.md", task.id));
        let mut file = Document::parse(&fs::read_to_string(&path).unwrap()).unwrap();
        file.set_scalar("updated", "2000-01-01T00:00:00Z");
        file.set_scalar("x-custom", "2030-05-01");
        file.set(
            "aliases",
            penta_base::front_matter::Value::List(vec!["a".into(), "b".into()]),
        );
        fs::write(&path, file.render()).unwrap();

        tasks.edit(&task.id, "New", "body", 2, &[], None).unwrap();

        let file = Document::parse(&fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(file.scalar("x-custom"), Some("2030-05-01"));
        assert_eq!(
            file.list("aliases"),
            Some(&["a".to_owned(), "b".to_owned()][..])
        );
        assert_ne!(file.scalar("updated"), Some("2000-01-01T00:00:00Z"));
    }

    fn due(day: u8, time: Option<(u8, u8, i16)>) -> Due {
        use crate::due::{Day, TimeOfDay};
        Due {
            date: Day {
                year: 2025,
                month: 6,
                day,
            },
            time: time.map(|(hour, minute, offset_minutes)| TimeOfDay {
                hour,
                minute,
                offset_minutes,
            }),
        }
    }

    #[test]
    fn a_new_task_has_no_due_date() {
        let dir = Scratch::new();
        let task = dir.store().add("x", 4, &[], None).unwrap();
        assert_eq!(task.due, None);
        assert!(!file_of(&dir, &task).contains("due"));
    }

    #[test]
    fn a_due_date_and_time_are_set_changed_and_cleared_by_editing() {
        let dir = Scratch::new();
        let (tasks, task) = edit_fixture(&dir);
        let edit = |d| tasks.edit(&task.id, "t", "", 4, &[], d).unwrap().due;

        assert_eq!(edit(Some(due(3, None))), Some(due(3, None)));
        assert!(file_of(&dir, &task).contains("due: 2025-06-03\n"));

        let timed = due(4, Some((14, 0, 120)));
        assert_eq!(edit(Some(timed)), Some(timed));
        assert!(file_of(&dir, &task).contains("due: 2025-06-04T14:00+02:00\n"));
        assert_eq!(list_of(&tasks)[0].due, Some(timed));

        // Clearing the date clears the time with it: one value.
        assert_eq!(edit(None), None);
        assert!(!file_of(&dir, &task).contains("due"));
    }

    #[test]
    fn an_impossible_due_date_is_refused_and_saves_nothing() {
        let dir = Scratch::new();
        let (tasks, task) = edit_fixture(&dir);
        let before = file_of(&dir, &task);
        let bad = [due(31, None), due(3, Some((24, 0, 0)))];
        for bad in bad {
            assert!(matches!(
                tasks.edit(&task.id, "new", "", 1, &[], Some(bad)),
                Err(Error::InvalidDue)
            ));
            assert!(matches!(
                tasks.add("x", 4, &[], Some(bad)),
                Err(Error::InvalidDue)
            ));
            assert!(matches!(
                tasks.add_subtask(&task.id, "x", 4, &[], Some(bad)),
                Err(Error::InvalidDue)
            ));
        }
        assert_eq!(file_of(&dir, &task), before);
        assert_eq!(titles(&tasks), ["Buy milk"]);
    }

    #[test]
    fn a_task_and_a_subtask_are_created_with_a_due_date() {
        let dir = Scratch::new();
        let tasks = dir.store();
        let parent = tasks.add("p", 4, &[], Some(due(3, None))).unwrap();
        let sub = tasks
            .add_subtask(&parent.id, "s", 4, &[], Some(due(5, Some((9, 30, 0)))))
            .unwrap();
        assert_eq!(parent.due, Some(due(3, None)));
        assert_eq!(sub.due, Some(due(5, Some((9, 30, 0)))));
        assert_eq!(
            list_of(&tasks).iter().map(|t| t.due).collect::<Vec<_>>(),
            [parent.due, sub.due]
        );
    }

    #[test]
    fn a_value_that_is_no_due_date_stays_until_one_is_set() {
        let dir = Scratch::new();
        let (tasks, task) = edit_fixture(&dir);
        let path = dir.0.join(format!("{}.md", task.id));
        let mut file = Document::parse(&file_of(&dir, &task)).unwrap();
        file.set_scalar("due", "someday");
        fs::write(&path, file.render()).unwrap();

        let edited = tasks.edit(&task.id, "New", "", 4, &[], None).unwrap();
        assert_eq!(edited.due, None);
        assert!(file_of(&dir, &task).contains("due: someday"));
        tasks
            .edit(&task.id, "New", "", 4, &[], Some(due(3, None)))
            .unwrap();
        assert!(file_of(&dir, &task).contains("due: 2025-06-03\n"));
    }

    #[test]
    fn a_change_that_changes_nothing_writes_nothing() {
        let dir = Scratch::new();
        let (tasks, task) = edit_fixture(&dir);
        tasks.edit(&task.id, "t", "body", 2, &[], None).unwrap();
        tasks.add_tag(&task.id, "home").unwrap();
        let path = dir.0.join(format!("{}.md", task.id));
        let mut file = Document::parse(&fs::read_to_string(&path).unwrap()).unwrap();
        file.set_scalar("updated", "2000-01-01T00:00:00Z");
        fs::write(&path, file.render()).unwrap();
        let before = fs::read_to_string(&path).unwrap();

        tasks
            .edit(&task.id, " t ", "body ", 2, &tag_names(&["home"]), None)
            .unwrap();
        tasks.add_tag(&task.id, "home").unwrap();
        tasks.remove_tag(&task.id, "away").unwrap();

        assert_eq!(fs::read_to_string(&path).unwrap(), before);
    }

    #[test]
    fn files_that_are_no_tasks_are_not_listed() {
        let dir = Scratch::new();
        let tasks = dir.store();
        fs::write(dir.0.join("notes.txt"), "x").unwrap();
        fs::write(dir.0.join("broken.md"), "---\ntitle: no end").unwrap();
        fs::write(dir.0.join("plain.md"), "no front matter").unwrap();
        assert!(titles(&tasks).is_empty());
    }

    /// The Tags suggested for `query`, leaving none out.
    fn known(tasks: &Tasks, query: &str) -> Vec<String> {
        tasks.suggest_tags(query, &[]).unwrap().matches
    }

    fn tagged(tasks: &Tasks, tags: &[&str]) -> Task {
        let task = tasks.add("t", 4, &[], None).unwrap();
        for tag in tags {
            tasks.add_tag(&task.id, tag).unwrap();
        }
        list_of(tasks).pop().unwrap()
    }

    #[test]
    fn tags_are_added_in_order_and_stored_as_a_block_list() {
        let dir = Scratch::new();
        let task = tagged(&dir.store(), &["home", "work/x"]);
        assert_eq!(task.tags, ["home", "work/x"]);
        let text = fs::read_to_string(dir.0.join(format!("{}.md", task.id))).unwrap();
        assert!(text.contains("tags:\n  - home\n  - work/x\n"), "{text}");
        assert_eq!(list_of(&dir.store()), [task]);
    }

    #[test]
    fn adding_a_tag_twice_keeps_one() {
        let dir = Scratch::new();
        assert_eq!(tagged(&dir.store(), &["a", "a"]).tags, ["a"]);
    }

    #[test]
    fn invalid_tags_are_refused_and_change_nothing() {
        let dir = Scratch::new();
        let tasks = dir.store();
        let task = tagged(&tasks, &["ok"]);
        for tag in ["", "Home", "a b", "/a", "a/", "a//b"] {
            assert!(matches!(
                tasks.add_tag(&task.id, tag),
                Err(Error::InvalidTag)
            ));
        }
        assert_eq!(list_of(&tasks), [task]);
    }

    #[test]
    fn removing_a_tag_keeps_the_others_and_ignores_a_missing_one() {
        let dir = Scratch::new();
        let tasks = dir.store();
        let task = tagged(&tasks, &["a", "b"]);
        assert_eq!(tasks.remove_tag(&task.id, "a").unwrap().tags, ["b"]);
        assert_eq!(tasks.remove_tag(&task.id, "zzz").unwrap().tags, ["b"]);
        let task = tasks.remove_tag(&task.id, "b").unwrap();
        assert!(task.tags.is_empty());
        let text = fs::read_to_string(dir.0.join(format!("{}.md", task.id))).unwrap();
        assert!(!text.contains("tags"), "{text}");
    }

    #[test]
    fn tagging_an_unknown_task_fails() {
        let dir = Scratch::new();
        assert!(matches!(
            dir.store().add_tag("abcdefgh", "a"),
            Err(Error::Io(e)) if e.kind() == io::ErrorKind::NotFound
        ));
    }

    #[test]
    fn editing_and_tagging_keep_each_other() {
        let dir = Scratch::new();
        let tasks = dir.store();
        let task = tagged(&tasks, &["a"]);
        let kept = tag_names(&["a"]);
        assert_eq!(
            tasks.edit(&task.id, "n", "d", 2, &kept, None).unwrap().tags,
            ["a"]
        );
        let task = tasks.add_tag(&task.id, "b").unwrap();
        assert_eq!((task.title.as_str(), task.priority), ("n", 2));
    }

    #[test]
    fn known_tags_are_suggested_sorted_and_once() {
        let dir = Scratch::new();
        let tasks = dir.store();
        tagged(&tasks, &["work/b", "home"]);
        tagged(&tasks, &["work/a", "home", "w"]);
        assert_eq!(known(&tasks, "w"), ["w", "work/a", "work/b"]);
        assert_eq!(known(&tasks, "").len(), 4);
        assert!(known(&tasks, "x").is_empty());
    }

    #[test]
    fn each_tag_put_on_a_task_raises_its_relevance() {
        let dir = Scratch::new();
        let tasks = dir.store();
        let task = tagged(&tasks, &["a", "b"]);
        tasks.add_tag(&task.id, "a").unwrap(); // carried already
        tasks
            .edit(&task.id, "t", "", 4, &tag_names(&["a", "b", "c"]), None)
            .unwrap();
        tasks.remove_tag(&task.id, "a").unwrap();
        tasks.add_tag(&task.id, "a").unwrap();
        tasks.add_subtask(&task.id, "s", 4, &[], None).unwrap();
        let relevance = |tag| tasks.tags().relevance(tag);
        assert_eq!((relevance("a"), relevance("b"), relevance("c")), (3, 2, 2));
        assert_eq!(known(&tasks, ""), ["a", "b", "c"]);
        tasks.reset_tag_relevance("a").unwrap();
        assert_eq!(known(&tasks, ""), ["b", "c", "a"]);
    }

    #[test]
    fn a_tag_color_is_set_and_reset() {
        let dir = Scratch::new();
        let tasks = dir.store();
        tagged(&tasks, &["home"]);
        tasks.set_tag_color("home", Some("#d0021b")).unwrap();
        assert_eq!(tasks.tags().color("home"), Some("#d0021b"));
        tasks.set_tag_color("home", None).unwrap();
        assert_eq!(tasks.tags().color("home"), None);
        tasks.set_tag_color("unknown", Some("#d0021b")).unwrap();
        assert!(!tasks.tags().contains("unknown"));
        assert!(tasks.set_tag_color("home", Some("red")).is_err());
    }

    #[test]
    fn a_tag_no_task_carries_any_more_is_still_suggested() {
        let dir = Scratch::new();
        let tasks = dir.store();
        let task = tagged(&tasks, &["gone", "kept"]);
        tasks.remove_tag(&task.id, "gone").unwrap();
        assert_eq!(known(&tasks, ""), ["gone", "kept"]);
    }

    #[test]
    fn tags_are_kept_in_the_tags_file_beside_the_context_folders() {
        let dir = Scratch::new();
        tagged(&dir.store(), &["home"]);
        let text = fs::read_to_string(dir.tags_file()).unwrap();
        assert_eq!(Tags::parse(&text).suggest("", &[]).matches, ["home"]);
    }

    #[test]
    fn saving_an_edit_adds_the_tags_the_file_carries() {
        let dir = Scratch::new();
        let (tasks, task) = edit_fixture(&dir);
        let path = dir.0.join(format!("{}.md", task.id));
        let text = fs::read_to_string(&path).unwrap();
        fs::write(
            &path,
            text.replace("priority:", "tags:\n  - hand\npriority:"),
        )
        .unwrap();
        assert!(known(&tasks, "").is_empty()); // not read yet
        tasks
            .edit(&task.id, "new", "", 4, &tag_names(&["hand"]), None)
            .unwrap();
        assert_eq!(known(&tasks, ""), ["hand"]);
    }

    #[test]
    fn reading_a_task_file_with_an_unknown_tag_adds_it() {
        let dir = Scratch::new();
        let tasks = dir.store();
        let task = tasks.add("t", 4, &[], None).unwrap();
        let path = dir.0.join(format!("{}.md", task.id));
        let text = fs::read_to_string(&path).unwrap();
        let text = text.replace("priority:", "tags:\n  - synced\n  - Bad Tag\npriority:");
        fs::write(&path, text).unwrap();
        list_of(&tasks);
        assert_eq!(known(&tasks, ""), ["synced"]);
    }

    #[test]
    fn deleting_a_tag_rewrites_only_the_tasks_carrying_it() {
        let dir = Scratch::new();
        let tasks = dir.store();
        let open = tagged(&tasks, &["home", "work"]);
        let other = tagged(&tasks, &["home"]);
        let path = |t: &Task| dir.0.join(format!("{}.md", t.id));
        let stamp = |t: &Task| {
            let mut file = Document::parse(&fs::read_to_string(path(t)).unwrap()).unwrap();
            file.set_scalar("updated", "2000-01-01T00:00:00Z");
            fs::write(path(t), file.render()).unwrap();
        };
        for task in [&open, &other] {
            stamp(task);
        }
        let other_text = fs::read_to_string(path(&other)).unwrap();

        tasks.delete_tag("work").unwrap();

        let file = Document::parse(&fs::read_to_string(path(&open)).unwrap()).unwrap();
        assert_eq!(tags_of(&file), ["home"]);
        assert_ne!(file.scalar("updated"), Some("2000-01-01T00:00:00Z"));
        assert_eq!(fs::read_to_string(path(&other)).unwrap(), other_text);
    }

    #[test]
    fn renaming_a_tag_rewrites_only_the_tasks_carrying_it_and_keeps_its_color_and_relevance() {
        let dir = Scratch::new();
        let tasks = dir.store();
        let open = tagged(&tasks, &["home", "wrok", "x"]);
        let other = tagged(&tasks, &["home"]);
        tasks.set_tag_color("wrok", Some("#d0021b")).unwrap();
        let path = |t: &Task| dir.0.join(format!("{}.md", t.id));
        let mut file = Document::parse(&fs::read_to_string(path(&open)).unwrap()).unwrap();
        file.set_scalar("updated", "2000-01-01T00:00:00Z");
        fs::write(path(&open), file.render()).unwrap();
        let other_text = fs::read_to_string(path(&other)).unwrap();

        tasks.rename_tag("wrok", "work").unwrap();

        let file = Document::parse(&fs::read_to_string(path(&open)).unwrap()).unwrap();
        assert_eq!(tags_of(&file), ["home", "work", "x"]);
        assert_ne!(file.scalar("updated"), Some("2000-01-01T00:00:00Z"));
        assert_eq!(fs::read_to_string(path(&other)).unwrap(), other_text);
        let known = tasks.tags();
        assert!(!known.contains("wrok"));
        assert_eq!(known.color("work"), Some("#d0021b"));
        assert_eq!(known.relevance("work"), 1);
        assert_eq!(known.relevance("home"), 2);
    }

    #[test]
    fn renaming_onto_a_known_tag_merges_keeping_one_copy_and_the_targets_color() {
        let dir = Scratch::new();
        let tasks = dir.store();
        let both = tagged(&tasks, &["x", "wrok", "work"]);
        let flipped = tagged(&tasks, &["work", "wrok"]);
        let old_only = tagged(&tasks, &["wrok"]);
        tasks.set_tag_color("wrok", Some("#d0021b")).unwrap();
        tasks.set_tag_color("work", Some("#00ff00")).unwrap();
        let tags_of_task = |t: &Task| {
            let text = fs::read_to_string(dir.0.join(format!("{}.md", t.id))).unwrap();
            tags_of(&Document::parse(&text).unwrap())
        };

        tasks.rename_tag("wrok", "work").unwrap();

        assert_eq!(tags_of_task(&both), ["x", "work"]);
        assert_eq!(tags_of_task(&flipped), ["work"]);
        assert_eq!(tags_of_task(&old_only), ["work"]);
        let known = tasks.tags();
        assert!(!known.contains("wrok"));
        assert_eq!(known.color("work"), Some("#00ff00"));
        assert_eq!(known.relevance("work"), 5);
    }

    #[test]
    fn a_rename_that_cannot_happen_is_invalid_input_and_changes_nothing() {
        let dir = Scratch::new();
        let tasks = dir.store();
        let task = tagged(&tasks, &["a", "b"]);
        let before = file_of(&dir, &task);
        for (old, new) in [("x", "y"), ("a", "Bad"), ("a", "a")] {
            let err = tasks.rename_tag(old, new).unwrap_err();
            assert_eq!(err.kind(), io::ErrorKind::InvalidInput, "{old} -> {new}");
        }
        assert_eq!(file_of(&dir, &task), before);
    }

    #[test]
    fn a_deleted_tag_is_gone_and_starts_grey_when_added_again() {
        let dir = Scratch::new();
        let tasks = dir.store();
        let task = tagged(&tasks, &["work"]);
        tasks.set_tag_color("work", Some("#d0021b")).unwrap();
        tasks.delete_tag("work").unwrap();
        assert!(!tasks.tags().contains("work"));
        tasks.add_tag(&task.id, "work").unwrap();
        assert!(tasks.tags().contains("work"));
        assert_eq!(tasks.tags().color("work"), None);
    }

    fn closing_fixture(dir: &Scratch) -> (Tasks, Task) {
        let tasks = dir.store();
        tasks.add("other", 4, &[], None).unwrap();
        let task = tasks.add("Buy milk", 4, &[], None).unwrap();
        (tasks, task)
    }

    fn file_of(dir: &Scratch, task: &Task) -> String {
        fs::read_to_string(dir.0.join(format!("{}.md", task.id))).unwrap()
    }

    #[test]
    fn a_pending_close_is_left_out() {
        let dir = Scratch::new();
        let (tasks, task) = closing_fixture(&dir);
        tasks.close(&task.id).unwrap();
        assert_eq!(titles(&tasks), ["other"]);
    }

    #[test]
    fn reverting_leaves_every_file_as_it_was() {
        let dir = Scratch::new();
        let (tasks, task) = closing_fixture(&dir);
        let before = file_of(&dir, &task);
        tasks.close(&task.id).unwrap();
        tasks.revert();
        tasks.commit().unwrap();
        assert_eq!(list_of(&tasks).len(), 2);
        assert_eq!(file_of(&dir, &task), before);
    }

    #[test]
    fn nothing_is_deleted_before_the_commit() {
        let dir = Scratch::new();
        let (tasks, task) = closing_fixture(&dir);
        let before = file_of(&dir, &task);
        tasks.close(&task.id).unwrap();
        assert_eq!(file_of(&dir, &task), before);
    }

    #[test]
    fn a_close_deletes_the_file_on_commit() {
        let dir = Scratch::new();
        let (tasks, task) = closing_fixture(&dir);
        tasks.close(&task.id).unwrap();
        tasks.commit().unwrap();
        assert!(!dir.0.join(format!("{}.md", task.id)).exists());
        assert_eq!(titles(&dir.store()), ["other"]);
        tasks.commit().unwrap(); // nothing pending: nothing to do
    }

    #[test]
    fn closing_leaves_the_other_tasks_files_as_they_were() {
        let dir = Scratch::new();
        let (tasks, task) = closing_fixture(&dir);
        let other = list_of(&tasks).remove(0);
        let before = file_of(&dir, &other);
        tasks.close(&task.id).unwrap();
        tasks.commit().unwrap();
        assert_eq!(file_of(&dir, &other), before);
    }

    #[test]
    fn closes_pile_up_until_reverted_or_committed_together() {
        let dir = Scratch::new();
        let tasks = dir.store();
        let first = tasks.add("first", 4, &[], None).unwrap();
        let second = tasks.add("second", 4, &[], None).unwrap();
        tasks.add("third", 4, &[], None).unwrap();
        tasks.close(&first.id).unwrap();
        tasks.close(&second.id).unwrap();
        assert!(tasks.close(&first.id).is_err()); // pending: no longer Open
        assert_eq!(titles(&tasks), ["third"]);
        tasks.revert();
        assert_eq!(titles(&tasks), ["first", "second", "third"]);
        tasks.close(&first.id).unwrap();
        tasks.close(&second.id).unwrap();
        tasks.commit().unwrap();
        assert_eq!(titles(&dir.store()), ["third"]);
    }

    #[test]
    fn closing_an_unknown_task_fails() {
        let dir = Scratch::new();
        assert!(dir.store().close("aaaaaaaaaaaa").is_err());
    }

    #[test]
    fn a_pending_close_deletes_the_file_whatever_was_edited_meanwhile() {
        let dir = Scratch::new();
        let (tasks, task) = closing_fixture(&dir);
        tasks.close(&task.id).unwrap();
        tasks.edit(&task.id, "Renamed", "", 1, &[], None).unwrap();
        tasks.commit().unwrap();
        assert!(!dir.0.join(format!("{}.md", task.id)).exists());
    }

    #[test]
    fn a_task_blocked_by_a_closed_task_is_no_longer_blocked() {
        let dir = Scratch::new();
        let tasks = dir.store();
        let blocker = tasks.add("blocker", 4, &[], None).unwrap();
        let waiting = tasks.add("waiting", 4, &[], None).unwrap();
        add_blocker(&tasks, &waiting.id, &blocker.id).unwrap();
        assert!(list_of(&tasks)[1].blocked);
        tasks.close(&blocker.id).unwrap();
        tasks.commit().unwrap();
        let rows = tasks.rows().unwrap();
        assert!(!rows[0].task.blocked && rows[0].task.blocked_by.is_empty());
    }

    fn subtask(tasks: &Tasks, parent: &Task, title: &str) -> Task {
        tasks.add_subtask(&parent.id, title, 4, &[], None).unwrap()
    }

    /// Each row's Title with its Parent's, in list order.
    fn tree(tasks: &Tasks) -> Vec<(String, Option<String>)> {
        let rows = tasks.rows().unwrap();
        rows.into_iter()
            .map(|r| (r.task.title, r.parent_title))
            .collect()
    }

    /// `(title, parent)` as `tree` lists them.
    fn sub(title: &str, parent: Option<&str>) -> (String, Option<String>) {
        (title.to_owned(), parent.map(str::to_owned))
    }

    /// A raw Task file, as Sync or another tool could leave it: `state` is
    /// "backlog" for one tagged so, anything else for an Active one.
    fn raw(dir: &Scratch, id: &str, state: &str, parent: Option<&str>) {
        let parent = parent.map_or(String::new(), |p| format!("parent: {p}\n"));
        let state = if state == "backlog" {
            "tags:\n  - backlog\n"
        } else {
            ""
        };
        let text = format!(
            "---\nid: {id}\ntitle: {id}\npriority: 4\n{state}{parent}updated: 2000-01-01T00:00:00Z\n---\n"
        );
        fs::create_dir_all(&dir.0).unwrap();
        fs::write(dir.0.join(format!("{id}.md")), text).unwrap();
    }

    #[test]
    fn a_subtask_is_listed_under_its_parent_in_the_parents_list() {
        let dir = Scratch::new();
        let tasks = dir.store();
        let parent = tasks
            .add("parent", 4, &tag_names(&["backlog"]), None)
            .unwrap();
        let child = subtask(&tasks, &parent, "child");
        let grandchild = subtask(&tasks, &child, "grandchild");
        subtask(&tasks, &parent, "second");
        assert_eq!(grandchild.parent.as_deref(), Some(child.id.as_str()));
        assert_eq!(
            tree(&tasks),
            [
                sub("parent", None),
                sub("child", Some("parent")),
                sub("grandchild", Some("child")),
                sub("second", Some("parent")),
            ]
        );
    }

    #[test]
    fn a_subtask_needs_an_open_parent_and_a_title() {
        let dir = Scratch::new();
        let tasks = dir.store();
        let parent = tasks.add("p", 4, &[], None).unwrap();
        assert!(matches!(
            tasks.add_subtask(&parent.id, " ", 4, &[], None),
            Err(Error::EmptyTitle)
        ));
        assert!(matches!(
            tasks.add_subtask("aaaaaaaaaaaa", "x", 4, &[], None),
            Err(Error::Io(e)) if e.kind() == io::ErrorKind::NotFound
        ));
    }

    #[test]
    fn closing_a_parent_closes_its_open_subtasks_in_one_pending_change() {
        let dir = Scratch::new();
        let tasks = dir.store();
        let parent = tasks.add("p", 4, &[], None).unwrap();
        let child = subtask(&tasks, &parent, "c");
        let grandchild = subtask(&tasks, &child, "g");
        let before = file_of(&dir, &child);
        tasks.close(&parent.id).unwrap();
        assert!(list_of(&tasks).is_empty());
        tasks.revert();
        tasks.commit().unwrap();
        assert_eq!(file_of(&dir, &child), before);

        tasks.close(&parent.id).unwrap();
        assert!(list_of(&tasks).is_empty());
        tasks.commit().unwrap();
        for task in [&parent, &child, &grandchild] {
            assert!(!dir.0.join(format!("{}.md", task.id)).exists());
        }
    }

    #[test]
    fn a_closed_subtask_leaves_the_list_once_the_close_is_committed() {
        let dir = Scratch::new();
        let tasks = dir.store();
        let parent = tasks.add("p", 4, &[], None).unwrap();
        let open = subtask(&tasks, &parent, "open");
        let gone = subtask(&tasks, &parent, "gone");
        tasks.close(&gone.id).unwrap();
        assert_eq!(titles(&tasks), ["p", "open"]);
        tasks.commit().unwrap();
        assert_eq!(list_of(&tasks)[1].id, open.id);
        assert_eq!(titles(&tasks), ["p", "open"]);
        tasks.close(&parent.id).unwrap();
        tasks.commit().unwrap();
        assert!(list_of(&tasks).is_empty());
    }

    #[test]
    fn an_orphan_becomes_top_level() {
        let dir = Scratch::new();
        let tasks = dir.store();
        raw(&dir, "aaaaaaaaaaaa", "backlog", Some("zzzzzzzzzzzz"));
        assert_eq!(titles(&tasks), ["aaaaaaaaaaaa"]);
    }

    #[test]
    fn a_parent_cycle_is_cut_at_the_smallest_item_id() {
        let dir = Scratch::new();
        let tasks = dir.store();
        raw(&dir, "bbbbbbbbbbbb", "active", Some("cccccccccccc"));
        raw(&dir, "cccccccccccc", "active", Some("aaaaaaaaaaaa"));
        raw(&dir, "aaaaaaaaaaaa", "active", Some("bbbbbbbbbbbb"));
        raw(&dir, "dddddddddddd", "active", Some("dddddddddddd"));
        let parents: HashMap<_, _> = tree(&tasks).into_iter().collect();
        let parent = |id: &str| parents[id].clone();
        assert_eq!(parent("aaaaaaaaaaaa"), None);
        assert_eq!(parent("dddddddddddd"), None);
        assert_eq!(parent("cccccccccccc").as_deref(), Some("aaaaaaaaaaaa"));
        assert_eq!(parent("bbbbbbbbbbbb").as_deref(), Some("cccccccccccc"));
    }

    #[test]
    fn a_copy_of_a_task_file_under_another_name_is_ignored() {
        let dir = Scratch::new();
        let tasks = dir.store();
        let task = tasks.add("original", 4, &[], None).unwrap();
        let copy = file_of(&dir, &task).replace("original", "copy");
        for name in [format!("{} 1.md", task.id), format!("~{}.md", task.id)] {
            fs::write(dir.0.join(name), &copy).unwrap();
        }
        tasks.edit(&task.id, "edited", "", 4, &[], None).unwrap();
        assert_eq!(titles(&tasks), ["edited"]);
    }

    #[test]
    fn committing_skips_a_subtask_removed_meanwhile() {
        let dir = Scratch::new();
        let tasks = dir.store();
        let parent = tasks.add("p", 4, &[], None).unwrap();
        let gone = subtask(&tasks, &parent, "gone");
        let kept = subtask(&tasks, &parent, "kept");
        tasks.close(&parent.id).unwrap();
        fs::remove_file(dir.0.join(format!("{}.md", gone.id))).unwrap();
        tasks.commit().unwrap();
        assert!(!dir.0.join(format!("{}.md", parent.id)).exists());
        assert!(!dir.0.join(format!("{}.md", kept.id)).exists());
        assert!(titles(&tasks).is_empty());
    }

    fn move_fixture(dir: &Scratch) -> (Tasks, [Task; 3]) {
        let tasks = dir.store();
        let [a, b, c] = ["a", "b", "c"].map(|t| tasks.add(t, 4, &[], None).unwrap());
        (tasks, [a, b, c])
    }

    #[test]
    fn equal_keys_sort_by_item_id() {
        let dir = Scratch::new();
        let tasks = dir.store();
        raw(&dir, "cccccccccccc", "active", None);
        raw(&dir, "aaaaaaaaaaaa", "active", None);
        raw(&dir, "bbbbbbbbbbbb", "active", None);
        assert_eq!(
            titles(&tasks),
            ["aaaaaaaaaaaa", "bbbbbbbbbbbb", "cccccccccccc"]
        );
    }

    /// A raw Subtask file with the Subtask position `key`, as Sync could leave
    /// several Subtasks with one key.
    fn raw_subtask(dir: &Scratch, id: &str, parent: &str, key: &str) {
        let text = format!(
            "---\nid: {id}\ntitle: {id}\nparent: {parent}\nsubtask-position: {key}\nupdated: 2000-01-01T00:00:00Z\n---\n"
        );
        fs::write(dir.0.join(format!("{id}.md")), text).unwrap();
    }

    #[test]
    fn a_subtask_moved_among_equal_keys_lands_in_place_and_the_others_shift() {
        let dir = Scratch::new();
        let tasks = dir.store();
        let parent = tasks.add("p", 4, &[], None).unwrap();
        let [b, c, d] = ["bbbbbbbbbbbb", "cccccccccccc", "dddddddddddd"];
        for id in [b, c, d] {
            raw_subtask(&dir, id, &parent.id, "1");
        }
        assert_eq!(subtask_titles(&tasks, &parent), [b, c, d]);
        tasks.move_subtask(d, Some(c)).unwrap();
        assert_eq!(subtask_titles(&dir.store(), &parent), [b, d, c]);
        tasks.move_subtask(b, None).unwrap();
        assert_eq!(subtask_titles(&dir.store(), &parent), [d, c, b]);
    }

    #[test]
    fn a_subtask_without_a_key_follows_the_keyed_ones_and_gets_one_on_a_move() {
        let dir = Scratch::new();
        let tasks = dir.store();
        let parent = tasks.add("p", 4, &[], None).unwrap();
        let (a, b) = ("aaaaaaaaaaaa", "bbbbbbbbbbbb");
        raw(&dir, a, "active", Some(&parent.id));
        raw_subtask(&dir, b, &parent.id, "7");
        let last = subtask(&tasks, &parent, "last");
        assert_eq!(subtask_titles(&tasks, &parent), [b, "last", a]);
        tasks.move_subtask(&last.id, Some(b)).unwrap();
        assert_eq!(subtask_titles(&tasks, &parent), ["last", b, a]);
    }

    fn subtask_titles(tasks: &Tasks, parent: &Task) -> Vec<String> {
        let rows = tasks.subtasks(&parent.id).unwrap();
        rows.into_iter().map(|r| r.task.title).collect()
    }

    #[test]
    fn a_subtask_moves_before_a_sibling_or_after_the_last() {
        let dir = Scratch::new();
        let (tasks, [a, ..]) = move_fixture(&dir);
        let [x, y, z] = ["x", "y", "z"].map(|t| subtask(&tasks, &a, t));
        let moved = tasks.move_subtask(&z.id, Some(&x.id)).unwrap();
        assert_eq!(moved.parent.as_deref(), Some(a.id.as_str()));
        assert_eq!(subtask_titles(&tasks, &a), ["z", "x", "y"]);
        tasks.move_subtask(&z.id, None).unwrap();
        assert_eq!(subtask_titles(&tasks, &a), ["x", "y", "z"]);
        tasks.move_subtask(&y.id, Some(&y.id)).unwrap();
        assert_eq!(subtask_titles(&dir.store(), &a), ["x", "y", "z"]);
    }

    #[test]
    fn a_subtask_move_rewrites_only_the_moved_subtask() {
        let dir = Scratch::new();
        let (tasks, [a, ..]) = move_fixture(&dir);
        let [x, y, z] = ["x", "y", "z"].map(|t| subtask(&tasks, &a, t));
        let before = (file_of(&dir, &a), file_of(&dir, &x), file_of(&dir, &y));
        tasks.move_subtask(&z.id, Some(&y.id)).unwrap();
        assert_eq!(
            (file_of(&dir, &a), file_of(&dir, &x), file_of(&dir, &y)),
            before
        );
    }

    #[test]
    fn a_subtask_is_refused_a_move_before_a_non_sibling() {
        let dir = Scratch::new();
        let (tasks, [a, b, _]) = move_fixture(&dir);
        let x = subtask(&tasks, &a, "x");
        let y = subtask(&tasks, &b, "y");
        let nested = subtask(&tasks, &x, "nested");
        for other in [&a, &b, &y, &nested] {
            assert!(matches!(
                tasks.move_subtask(&x.id, Some(&other.id)),
                Err(Error::NotASibling)
            ));
        }
        assert!(matches!(
            tasks.move_subtask(&a.id, None),
            Err(Error::NotASibling)
        ));
        assert_eq!(subtask_titles(&tasks, &a), ["x"]);
    }

    #[test]
    fn a_task_made_a_subtask_goes_last_in_its_new_parents_subtask_order() {
        let dir = Scratch::new();
        let (tasks, [a, b, c]) = move_fixture(&dir);
        subtask(&tasks, &a, "x");
        let y = subtask(&tasks, &b, "y");
        let made = tasks.make_subtask(&c.id, &a.id).unwrap();
        assert_eq!(made.parent.as_deref(), Some(a.id.as_str()));
        tasks.make_subtask(&y.id, &a.id).unwrap();
        assert_eq!(subtask_titles(&dir.store(), &a), ["x", "c", "y"]);
        assert!(subtask_titles(&tasks, &b).is_empty());
    }

    #[test]
    fn a_task_made_a_subtask_keeps_its_tags_and_its_own_subtasks() {
        let dir = Scratch::new();
        let tasks = dir.store();
        let a = tasks.add("a", 4, &tag_names(&["work"]), None).unwrap();
        let b = tasks.add("b", 4, &tag_names(&["home"]), None).unwrap();
        let nested = subtask(&tasks, &b, "nested");
        let made = tasks.make_subtask(&b.id, &a.id).unwrap();
        assert_eq!(made.tags, ["home"]);
        assert_eq!(subtask_titles(&tasks, &b), [nested.title]);
    }

    #[test]
    fn making_a_task_a_subtask_of_its_parent_again_changes_nothing() {
        let dir = Scratch::new();
        let (tasks, [a, ..]) = move_fixture(&dir);
        let [x, _] = ["x", "y"].map(|t| subtask(&tasks, &a, t));
        let before = file_of(&dir, &x);
        tasks.make_subtask(&x.id, &a.id).unwrap();
        assert_eq!(file_of(&dir, &x), before);
        assert_eq!(subtask_titles(&tasks, &a), ["x", "y"]);
    }

    #[test]
    fn a_task_is_refused_as_a_subtask_of_itself_or_of_its_own_subtasks() {
        let dir = Scratch::new();
        let (tasks, [a, b, _]) = move_fixture(&dir);
        let x = subtask(&tasks, &a, "x");
        let nested = subtask(&tasks, &x, "nested");
        let before = file_of(&dir, &a);
        for parent in [&a, &x, &nested] {
            assert!(matches!(
                tasks.make_subtask(&a.id, &parent.id),
                Err(Error::SubtaskOfItself)
            ));
        }
        assert_eq!(file_of(&dir, &a), before);
        for (id, parent) in [(a.id.as_str(), "zzzzzzzzzzzz"), ("zzzzzzzzzzzz", &b.id)] {
            assert!(matches!(
                tasks.make_subtask(id, parent),
                Err(Error::Io(e)) if e.kind() == io::ErrorKind::NotFound
            ));
        }
    }

    fn created_of(dir: &Scratch, id: &str) -> Option<String> {
        let text = fs::read_to_string(dir.0.join(format!("{id}.md"))).unwrap();
        Document::parse(&text)?.scalar("created").map(str::to_owned)
    }

    #[test]
    fn a_new_task_gets_created_once_and_edits_never_change_it() {
        let dir = Scratch::new();
        let tasks = dir.store();
        let task = tasks.add("a", 4, &[], None).unwrap();
        let created = created_of(&dir, &task.id).unwrap();
        assert!(created.len() == 20 && created.ends_with('Z'), "{created}");
        tasks.edit(&task.id, "b", "", 1, &[], None).unwrap();
        tasks.add_tag(&task.id, "x").unwrap();
        assert_eq!(created_of(&dir, &task.id), Some(created));
    }

    #[test]
    fn a_new_task_or_subtask_follows_the_others_by_created() {
        let dir = Scratch::new();
        let tasks = dir.store();
        let parent = tasks.add("p", 4, &[], None).unwrap();
        tasks.add("next", 4, &[], None).unwrap();
        let child = subtask(&tasks, &parent, "child");
        subtask(&tasks, &child, "grandchild");
        tasks.add("last", 4, &[], None).unwrap();
        let rows: Vec<_> = tasks
            .rows()
            .unwrap()
            .into_iter()
            .map(|r| r.task.title)
            .collect();
        assert_eq!(rows, ["p", "next", "child", "grandchild", "last"]);
    }

    /// Adds `blocker` to what `id` is Blocked by, via `set_blocked_by`.
    fn add_blocker(tasks: &Tasks, id: &str, blocker: &str) -> Result<Task, Error> {
        let blockers = tasks.load()?.get(id).map(|n| n.blocked_by.clone());
        let mut blockers = blockers.unwrap_or_default();
        blockers.push(blocker.to_owned());
        tasks.set_blocked_by(id, &blockers)
    }

    #[test]
    fn set_blocked_by_replaces_in_one_write_in_the_order_given() {
        let dir = Scratch::new();
        let tasks = dir.store();
        let (a, b) = two_tasks(&tasks);
        let c = tasks.add("c", 4, &[], None).unwrap();
        let d = tasks.add("d", 4, &[], None).unwrap();
        add_blocker(&tasks, &a.id, &b.id).unwrap();
        let blockers = [d.id.clone(), c.id.clone(), d.id.clone()];
        tasks.set_blocked_by(&a.id, &blockers).unwrap();
        let ids = |t: Task| t.blocked_by.into_iter().map(|b| b.id).collect::<Vec<_>>();
        assert_eq!(ids(listed(&tasks, &a.id)), [d.id.clone(), c.id.clone()]);
        let before = file_of(&dir, &a);
        tasks.set_blocked_by(&a.id, &blockers).unwrap(); // unchanged: no write
        assert_eq!(file_of(&dir, &a), before);
    }

    #[test]
    fn one_refused_blocker_saves_nothing() {
        let dir = Scratch::new();
        let tasks = dir.store();
        let (a, b) = two_tasks(&tasks);
        let c = tasks.add("c", 4, &[], None).unwrap();
        add_blocker(&tasks, &b.id, &a.id).unwrap();
        let before = file_of(&dir, &a);
        let blockers = [c.id.clone(), b.id.clone()]; // b is Blocked by a: a loop
        assert!(matches!(
            tasks.set_blocked_by(&a.id, &blockers),
            Err(Error::BlockedByLoop)
        ));
        assert_eq!(file_of(&dir, &a), before);
    }

    #[test]
    fn set_blocked_by_drops_missing_tasks() {
        let dir = Scratch::new();
        let tasks = dir.store();
        let (a, b) = two_tasks(&tasks);
        let blockers = ["aaaaaaaaaaaa".to_owned(), b.id.clone()];
        tasks.set_blocked_by(&a.id, &blockers).unwrap();
        assert!(file_of(&dir, &a).contains(&format!("blocked-by:\n  - {}\n", b.id)));
        assert!(!file_of(&dir, &a).contains("aaaaaaaaaaaa"));
        assert!(matches!(
            tasks.set_blocked_by("aaaaaaaaaaaa", &[]),
            Err(Error::Io(e)) if e.kind() == io::ErrorKind::NotFound
        ));
    }

    fn two_tasks(tasks: &Tasks) -> (Task, Task) {
        (
            tasks.add("a", 4, &[], None).unwrap(),
            tasks.add("b", 4, &tag_names(&["backlog"]), None).unwrap(),
        )
    }

    fn listed(tasks: &Tasks, id: &str) -> Task {
        list_of(tasks).into_iter().find(|t| t.id == id).unwrap()
    }

    #[test]
    fn blocked_by_is_stored_as_a_block_list_and_listed_with_its_blockers() {
        let dir = Scratch::new();
        let tasks = dir.store();
        let (a, b) = two_tasks(&tasks);
        add_blocker(&tasks, &a.id, &b.id).unwrap();
        add_blocker(&tasks, &a.id, &b.id).unwrap(); // twice keeps one
        assert!(file_of(&dir, &a).contains(&format!("blocked-by:\n  - {}\n", b.id)));
        let a = listed(&dir.store(), &a.id);
        assert!(a.blocked);
        assert_eq!(
            a.blocked_by,
            [Blocker {
                id: b.id.clone(),
                title: "b".into(),
            }]
        );
        assert!(!listed(&tasks, &b.id).blocked);
    }

    #[test]
    fn setting_no_blockers_unblocks_and_drops_the_property() {
        let dir = Scratch::new();
        let tasks = dir.store();
        let (a, b) = two_tasks(&tasks);
        add_blocker(&tasks, &a.id, &b.id).unwrap();
        tasks.set_blocked_by(&a.id, &[]).unwrap();
        assert!(!listed(&tasks, &a.id).blocked);
        assert!(!file_of(&dir, &a).contains("blocked-by"));
    }

    #[test]
    fn a_task_stays_blocked_until_every_blocker_is_closed() {
        let dir = Scratch::new();
        let tasks = dir.store();
        let (a, b) = two_tasks(&tasks);
        let c = tasks.add("c", 4, &[], None).unwrap();
        add_blocker(&tasks, &a.id, &b.id).unwrap();
        add_blocker(&tasks, &a.id, &c.id).unwrap();
        tasks.close(&b.id).unwrap();
        assert!(listed(&tasks, &a.id).blocked);
        tasks.commit().unwrap();
        assert!(listed(&tasks, &a.id).blocked);
        tasks.close(&c.id).unwrap();
        assert!(!listed(&tasks, &a.id).blocked);
        tasks.revert();
        assert!(listed(&tasks, &a.id).blocked);
        tasks.close(&c.id).unwrap();
        tasks.commit().unwrap();
        let a = listed(&tasks, &a.id);
        assert!(!a.blocked);
        assert!(a.blocked_by.is_empty());
    }

    #[test]
    fn a_blocked_task_can_still_be_closed() {
        let dir = Scratch::new();
        let tasks = dir.store();
        let (a, b) = two_tasks(&tasks);
        add_blocker(&tasks, &a.id, &b.id).unwrap();
        tasks.close(&a.id).unwrap();
        tasks.commit().unwrap();
        assert!(!dir.0.join(format!("{}.md", a.id)).exists());
    }

    #[test]
    fn senseless_blocked_by_is_refused_and_changes_nothing() {
        let dir = Scratch::new();
        let tasks = dir.store();
        let (a, b) = two_tasks(&tasks);
        let sub = subtask(&tasks, &a, "sub");
        add_blocker(&tasks, &a.id, &b.id).unwrap();
        let before = file_of(&dir, &a);
        assert!(matches!(
            add_blocker(&tasks, &a.id, &a.id),
            Err(Error::BlockedByItself)
        ));
        assert!(matches!(
            add_blocker(&tasks, &sub.id, &a.id),
            Err(Error::BlockedByParent)
        ));
        assert!(matches!(
            add_blocker(&tasks, &a.id, &sub.id),
            Err(Error::BlockedBySubtask)
        ));
        assert!(matches!(
            add_blocker(&tasks, &b.id, &a.id),
            Err(Error::BlockedByLoop)
        ));
        let c = tasks.add("c", 4, &[], None).unwrap();
        add_blocker(&tasks, &b.id, &c.id).unwrap();
        assert!(matches!(
            add_blocker(&tasks, &c.id, &a.id),
            Err(Error::BlockedByLoop)
        ));
        assert_eq!(file_of(&dir, &a), before);
    }

    #[test]
    fn blocker_candidates_leave_out_what_set_blocked_by_refuses() {
        let dir = Scratch::new();
        let tasks = dir.store();
        let a = tasks.add("a", 4, &[], None).unwrap();
        let sub = tasks.add_subtask(&a.id, "sub", 4, &[], None).unwrap();
        let b = tasks.add("b", 4, &tag_names(&["backlog"]), None).unwrap();
        let c = tasks.add("c", 4, &[], None).unwrap();
        let d = tasks.add("d", 4, &tag_names(&["backlog"]), None).unwrap();
        let e = tasks.add("e", 4, &[], None).unwrap();
        let gone = tasks.add("gone", 4, &[], None).unwrap();
        tasks.close(&gone.id).unwrap();
        tasks.commit().unwrap();
        add_blocker(&tasks, &b.id, &a.id).unwrap(); // direct loop for a
        add_blocker(&tasks, &c.id, &b.id).unwrap(); // longer loop for a
        add_blocker(&tasks, &a.id, &e.id).unwrap(); // current Blocker
        let titles = |id: &str| -> Vec<String> {
            let rows = tasks.blocker_candidates(id).unwrap();
            rows.into_iter().map(|r| r.task.title).collect()
        };
        assert_eq!(titles(&a.id), ["d"]);
        assert_eq!(titles(&sub.id), ["b", "c", "d", "e"]); // not a, its Parent
        assert_eq!(titles(&d.id), ["a", "sub", "b", "c", "e"]);
        assert!(matches!(
            tasks.blocker_candidates(&gone.id),
            Err(Error::Io(e)) if e.kind() == io::ErrorKind::NotFound
        ));
    }

    /// `raw` with a `blocked-by` list.
    fn raw_blocked(dir: &Scratch, id: &str, state: &str, blockers: &[&str]) {
        raw(dir, id, state, None);
        let path = dir.0.join(format!("{id}.md"));
        let list: String = blockers.iter().map(|b| format!("  - {b}\n")).collect();
        let text = fs::read_to_string(&path).unwrap().replace(
            "priority: 4\n",
            &format!("priority: 4\nblocked-by:\n{list}"),
        );
        fs::write(path, text).unwrap();
    }

    #[test]
    fn a_blocked_by_pointing_at_a_missing_task_is_ignored_and_dropped_at_the_next_save() {
        let dir = Scratch::new();
        let tasks = dir.store();
        raw_blocked(&dir, "aaaaaaaaaaaa", "active", &["zzzzzzzzzzzz"]);
        let a = listed(&tasks, "aaaaaaaaaaaa");
        assert!(!a.blocked && a.blocked_by.is_empty());
        assert!(file_of(&dir, &a).contains("zzzzzzzzzzzz"));
        tasks.edit("aaaaaaaaaaaa", "t", "", 4, &[], None).unwrap();
        assert!(!file_of(&dir, &a).contains("blocked-by"));
    }

    #[test]
    fn a_blocked_by_loop_left_by_sync_is_tolerated() {
        let dir = Scratch::new();
        let tasks = dir.store();
        raw_blocked(&dir, "aaaaaaaaaaaa", "active", &["bbbbbbbbbbbb"]);
        raw_blocked(&dir, "bbbbbbbbbbbb", "active", &["aaaaaaaaaaaa"]);
        raw_blocked(&dir, "cccccccccccc", "active", &["cccccccccccc"]);
        let listed = list_of(&tasks);
        assert_eq!(listed.len(), 3);
        assert!(listed.iter().all(|t| t.blocked));
        let d = tasks.add("d", 4, &[], None).unwrap();
        add_blocker(&tasks, &d.id, "aaaaaaaaaaaa").unwrap();
        assert!(matches!(
            add_blocker(&tasks, "bbbbbbbbbbbb", &d.id),
            Err(Error::BlockedByLoop)
        ));
    }

    #[test]
    fn a_file_changed_added_or_removed_outside_the_app_shows_up() {
        let dir = Scratch::new();
        let tasks = dir.store();
        let kept = tasks.add("kept", 4, &[], None).unwrap();
        let other = tasks.add("other", 4, &[], None).unwrap();
        assert_eq!(titles(&tasks), ["kept", "other"]);

        let path = dir.0.join(format!("{}.md", kept.id));
        let text = fs::read_to_string(&path)
            .unwrap()
            .replace("kept", "changed");
        fs::write(&path, text).unwrap();
        raw(&dir, "aaaaaaaaaaaa", "active", None);
        fs::remove_file(dir.0.join(format!("{}.md", other.id))).unwrap();
        let sorted = |mut titles: Vec<String>| {
            titles.sort();
            titles
        };
        assert_eq!(sorted(titles(&tasks)), ["aaaaaaaaaaaa", "changed"]);
        assert_eq!(sorted(titles(&dir.store())), ["aaaaaaaaaaaa", "changed"]);
    }

    #[test]
    fn rows_list_each_task_before_its_subtasks() {
        let dir = Scratch::new();
        let tasks = dir.store();
        let parent = tasks.add("parent", 4, &[], None).unwrap();
        tasks
            .add_subtask(&parent.id, "child", 4, &[], None)
            .unwrap();
        tasks.add("other", 4, &[], None).unwrap();
        let rows: Vec<_> = tasks
            .rows()
            .unwrap()
            .into_iter()
            .map(|r| (r.task.title, r.parent_title, r.open_subtasks))
            .collect();
        let some = |t: &str| Some(t.to_owned());
        assert_eq!(
            rows,
            [
                ("parent".to_owned(), None, 1),
                ("child".to_owned(), some("parent"), 0),
                ("other".to_owned(), None, 0)
            ]
        );
    }

    #[test]
    fn subtasks_are_the_direct_open_ones_in_order_with_list_markers() {
        let dir = Scratch::new();
        let tasks = dir.store();
        let top = tasks.add("top", 4, &tag_names(&["backlog"]), None).unwrap();
        let first = subtask(&tasks, &top, "first");
        let second = subtask(&tasks, &top, "second");
        subtask(&tasks, &first, "grandchild");
        let done = subtask(&tasks, &top, "done");
        let rejected = subtask(&tasks, &top, "rejected");
        tasks
            .add("other", 4, &tag_names(&["backlog"]), None)
            .unwrap();
        tasks.close(&rejected.id).unwrap();
        tasks.commit().unwrap();
        tasks.close(&done.id).unwrap();
        let rows = tasks.subtasks(&top.id).unwrap();
        let shown: Vec<_> = rows
            .iter()
            .map(|r| (r.task.title.as_str(), r.open_subtasks))
            .collect();
        assert_eq!(shown, [("first", 1), ("second", 0)]);
        assert_eq!(rows[1].task.id, second.id);
        assert_eq!(rows[1].parent_title.as_deref(), Some("top"));
        assert!(tasks.subtasks(&second.id).unwrap().is_empty());
    }

    #[test]
    fn a_task_that_is_parent_and_subtask_has_both_markers() {
        let dir = Scratch::new();
        let tasks = dir.store();
        let top = tasks.add("top", 4, &[], None).unwrap();
        let mid = subtask(&tasks, &top, "mid");
        subtask(&tasks, &mid, "leaf");
        let rows = tasks.rows().unwrap();
        let mid = &rows[1];
        assert_eq!(mid.parent_title.as_deref(), Some("top"));
        assert_eq!(mid.open_subtasks, 1);
    }

    #[test]
    fn closed_subtasks_are_not_counted() {
        let dir = Scratch::new();
        let tasks = dir.store();
        let parent = tasks.add("p", 4, &[], None).unwrap();
        let done = subtask(&tasks, &parent, "done");
        let rejected = subtask(&tasks, &parent, "rejected");
        subtask(&tasks, &parent, "open");
        tasks.close(&done.id).unwrap();
        tasks.commit().unwrap();
        tasks.close(&rejected.id).unwrap();
        tasks.commit().unwrap();
        let rows = tasks.rows().unwrap();
        assert_eq!(rows[0].open_subtasks, 1);
        assert_eq!(rows.len(), 2);
    }

    #[test]
    fn a_pending_closed_subtask_is_no_longer_listed_or_counted() {
        let dir = Scratch::new();
        let tasks = dir.store();
        let parent = tasks.add("p", 4, &[], None).unwrap();
        let child = subtask(&tasks, &parent, "c");
        tasks.close(&child.id).unwrap();
        let rows = tasks.rows().unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].open_subtasks, 0);
    }

    #[test]
    fn tasks_live_on_any_files() {
        let files = Arc::new(penta_base::files::MemoryFiles::default());
        let tasks = Tasks::open_in(files.clone(), "Tasks");
        let task = tasks.add("Buy milk", 4, &[], None).unwrap();
        tasks.add_tag(&task.id, "home").unwrap();
        assert_eq!(known(&tasks, "h"), ["home"]);
        let listed = list_of(&tasks);
        assert_eq!(
            (listed[0].title.as_str(), listed[0].tags.clone()),
            ("Buy milk", vec!["home".to_owned()])
        );
        let changed = files.take_changes();
        assert_eq!(changed.len(), 2, "{changed:?}"); // the Task and the Tags
        assert!(changed.contains(&PathBuf::from("Tags/tags.json")));
        assert!(changed.contains(&PathBuf::from(format!("Tasks/{}.md", task.id))));
    }

    /// `MemoryFiles` that counts the reads of each path, and can fail the next read of one.
    #[derive(Debug, Default)]
    struct CountingFiles {
        inner: penta_base::files::MemoryFiles,
        reads: Mutex<HashMap<PathBuf, usize>>,
        failing: Mutex<Option<PathBuf>>,
    }

    impl CountingFiles {
        /// The reads since the last call, by path.
        fn take_reads(&self) -> HashMap<PathBuf, usize> {
            std::mem::take(&mut *self.reads.lock().unwrap())
        }
    }

    impl Files for CountingFiles {
        fn read_bytes(&self, path: &Path) -> io::Result<Vec<u8>> {
            *self.reads.lock().unwrap().entry(path.into()).or_default() += 1;
            let mut failing = self.failing.lock().unwrap();
            if failing.as_deref() == Some(path) {
                *failing = None;
                return Err(io::ErrorKind::PermissionDenied.into());
            }
            self.inner.read_bytes(path)
        }
        fn write_bytes(&self, path: &Path, bytes: &[u8]) -> io::Result<()> {
            self.inner.write_bytes(path, bytes)
        }
        fn exists(&self, path: &Path) -> bool {
            self.inner.exists(path)
        }
        fn remove(&self, path: &Path) -> io::Result<()> {
            self.inner.remove(path)
        }
        fn list(&self, folder: &Path) -> io::Result<Vec<penta_base::files::Listed>> {
            self.inner.list(folder)
        }
        fn list_folders(&self, folder: &Path) -> io::Result<Vec<String>> {
            self.inner.list_folders(folder)
        }
        fn make_folder(&self, folder: &Path) -> io::Result<()> {
            self.inner.make_folder(folder)
        }
        fn rename(&self, from: &Path, to: &Path) -> io::Result<()> {
            self.inner.rename(from, to)
        }
        fn remove_folder(&self, folder: &Path) -> io::Result<()> {
            self.inner.remove_folder(folder)
        }
    }

    fn counted() -> (Arc<CountingFiles>, Tasks) {
        let files = Arc::new(CountingFiles::default());
        let tasks = Tasks::open_in(files.clone(), "Tasks");
        (files, tasks)
    }

    fn task_path(task: &Task) -> PathBuf {
        PathBuf::from(format!("Tasks/{}.md", task.id))
    }

    #[test]
    fn listing_twice_reads_each_task_file_once() {
        let (files, tasks) = counted();
        let a = tasks.add("a", 4, &[], None).unwrap();
        let b = tasks.add("b", 4, &[], None).unwrap();
        // Creating `b` read `a` already; that read counts.
        tasks.rows().unwrap();
        tasks.rows().unwrap();
        let reads = files.take_reads();
        assert_eq!(reads.get(&task_path(&a)), Some(&1));
        assert_eq!(reads.get(&task_path(&b)), Some(&1));
    }

    #[test]
    fn a_change_made_here_shows_and_rereads_only_that_file() {
        let (files, tasks) = counted();
        let a = tasks.add("a", 4, &[], None).unwrap();
        let b = tasks.add("b", 4, &[], None).unwrap();
        tasks.rows().unwrap();
        tasks.edit(&a.id, "A", "", 1, &[], None).unwrap();
        tasks.add_tag(&a.id, "home").unwrap();
        files.take_reads();
        let rows = tasks.rows().unwrap();
        let shown = rows.iter().find(|r| r.task.id == a.id).unwrap();
        assert_eq!((shown.task.title.as_str(), shown.task.tags.len()), ("A", 1));
        let reads = files.take_reads();
        assert_eq!(reads.get(&task_path(&a)), Some(&1));
        assert_eq!(reads.get(&task_path(&b)), None);

        tasks.close(&b.id).unwrap();
        tasks.commit().unwrap();
        files.take_reads();
        assert_eq!(titles(&tasks), ["A"]);
        let reads = files.take_reads();
        assert!(!reads.contains_key(&task_path(&a)), "{reads:?}");
    }

    #[test]
    fn a_file_changed_behind_the_stores_back_shows() {
        let (files, tasks) = counted();
        let a = tasks.add("a", 4, &[], None).unwrap();
        let b = tasks.add("b", 4, &[], None).unwrap();
        tasks.rows().unwrap();
        let text = files.inner.read(&task_path(&a)).unwrap();
        files
            .inner
            .load(&task_path(&a), text.replace("title: a", "title: rewritten"));
        files.inner.unload(&task_path(&b));
        let c = "00000000-0000-0000-0000-00000000000c";
        let added = text
            .replace(a.id.as_str(), c)
            .replace("title: a", "title: added");
        files.inner.load(Path::new(&format!("Tasks/{c}.md")), added);
        let mut shown = titles(&tasks);
        shown.sort();
        assert_eq!(shown, ["added", "rewritten"]);
    }

    #[test]
    fn malformed_and_misnamed_files_stay_out_and_are_not_reread() {
        let (files, tasks) = counted();
        let a = tasks.add("a", 4, &[], None).unwrap();
        let text = files.inner.read(&task_path(&a)).unwrap();
        files
            .inner
            .load(Path::new("Tasks/broken.md"), "no front matter".into());
        files.inner.load(Path::new("Tasks/copy.md"), text);
        assert_eq!(titles(&tasks), ["a"]);
        files.take_reads();
        assert_eq!(titles(&tasks), ["a"]);
        assert!(files.take_reads().is_empty());
    }

    #[test]
    fn a_file_that_failed_to_read_is_read_again() {
        let (files, tasks) = counted();
        let a = tasks.add("a", 4, &[], None).unwrap();
        *files.failing.lock().unwrap() = Some(task_path(&a));
        assert!(titles(&tasks).is_empty());
        assert_eq!(titles(&tasks), ["a"]);
    }

    #[test]
    fn a_tag_dropped_from_a_replaced_tags_file_comes_back() {
        let (files, tasks) = counted();
        let a = tasks.add("a", 4, &["home".to_owned()], None).unwrap();
        tasks.rows().unwrap();
        files
            .inner
            .load(Path::new(Tags::FILE), Tags::default().render());
        assert!(!tasks.tags().contains("home"));
        tasks.rows().unwrap();
        assert!(tasks.tags().contains("home"), "{a:?}");
    }

    #[test]
    fn a_task_is_created_whole_in_one_write() {
        let dir = Scratch::new();
        let tasks = dir.store();
        let parent = tasks.add("p", 4, &tag_names(&["work"]), None).unwrap();
        let blocker = tasks.add("b", 4, &[], None).unwrap();
        let task = tasks
            .create(NewTask {
                description: " Two litres \n".into(),
                priority: 2,
                tags: tag_names(&["home", "work"]),
                parent: Some(parent.id.clone()),
                blocked_by: vec![blocker.id.clone(), "gone".into(), blocker.id.clone()],
                ..NewTask::titled("Milk")
            })
            .unwrap();
        assert_eq!(task.description, "Two litres");
        assert_eq!(task.tags, ["work", "home"]);
        let row = tasks.row(&task.id).unwrap().unwrap();
        assert_eq!(row.task.parent, Some(parent.id));
        assert_eq!(row.task.blocked_by.len(), 1);
        assert_eq!(row.task.blocked_by[0].id, blocker.id);
        // Written once: `updated` never moved past `created`.
        let text = tasks.markdown(&task.id).unwrap();
        let file = Document::parse(&text).unwrap();
        assert_eq!(file.scalar("created"), file.scalar("updated"));
    }

    #[test]
    fn a_subtask_blocked_by_its_parent_is_refused_before_saving() {
        let dir = Scratch::new();
        let tasks = dir.store();
        let parent = tasks.add("p", 4, &[], None).unwrap().id;
        let refused = tasks.create(NewTask {
            parent: Some(parent.clone()),
            blocked_by: vec![parent],
            ..NewTask::titled("s")
        });
        assert!(matches!(refused, Err(Error::BlockedByParent)));
        assert_eq!(tasks.rows().unwrap().len(), 1);
    }
}
