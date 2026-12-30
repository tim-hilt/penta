//! The Tasks surface of the UniFFI library (ADR-0007): the Tasks store. The
//! logic lives in `penta-tasks`.

use std::path::Path;
use std::sync::{Arc, Mutex};

use crate::bookmarks::BookmarkStore;
use crate::bridge;
use crate::notes::NoteStore;
use penta_base::tags::{Entry as TagEntry, Suggestions as TagSuggestions, Tags};
use penta_tasks::{
    Blocker, Day, DayName, Direction, Due, DueLabel, DueNotification, Error, Filter, FilterSort,
    FilterSortKey, NewTask, NotifyAt, Now, QuickAdd, QuickShortcut, Row, ShortcutMeaning, TagQuery,
    Task, Tasks, TimeOfDay, Urgency,
};

/// Why a Task wasn't saved or the Tasks couldn't be read.
#[derive(Debug, uniffi::Error)]
#[uniffi(flat_error)]
pub enum TasksError {
    EmptyTitle,
    InvalidTag,
    InvalidDue,
    BlockedByItself,
    BlockedByParent,
    BlockedBySubtask,
    BlockedByLoop,
    NotASibling,
    SubtaskOfItself,
    EmptyFilterTitle,
    InvalidQuery(String),
    InvalidGroupBy(String),
    Failed(String),
}

impl std::fmt::Display for TasksError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmptyTitle => Error::EmptyTitle.fmt(f),
            Self::InvalidTag => Error::InvalidTag.fmt(f),
            Self::InvalidDue => Error::InvalidDue.fmt(f),
            Self::BlockedByItself => Error::BlockedByItself.fmt(f),
            Self::BlockedByParent => Error::BlockedByParent.fmt(f),
            Self::BlockedBySubtask => Error::BlockedBySubtask.fmt(f),
            Self::BlockedByLoop => Error::BlockedByLoop.fmt(f),
            Self::NotASibling => Error::NotASibling.fmt(f),
            Self::SubtaskOfItself => Error::SubtaskOfItself.fmt(f),
            Self::EmptyFilterTitle => Error::EmptyFilterTitle.fmt(f),
            Self::InvalidQuery(message) | Self::InvalidGroupBy(message) => f.write_str(message),
            Self::Failed(message) => f.write_str(message),
        }
    }
}

impl From<std::io::Error> for TasksError {
    fn from(e: std::io::Error) -> Self {
        Self::Failed(e.to_string())
    }
}

impl From<Error> for TasksError {
    fn from(e: Error) -> Self {
        match e {
            Error::EmptyTitle => Self::EmptyTitle,
            Error::InvalidTag => Self::InvalidTag,
            Error::InvalidDue => Self::InvalidDue,
            Error::BlockedByItself => Self::BlockedByItself,
            Error::BlockedByParent => Self::BlockedByParent,
            Error::BlockedBySubtask => Self::BlockedBySubtask,
            Error::BlockedByLoop => Self::BlockedByLoop,
            Error::NotASibling => Self::NotASibling,
            Error::SubtaskOfItself => Self::SubtaskOfItself,
            Error::EmptyFilterTitle => Self::EmptyFilterTitle,
            Error::InvalidQuery(e) => Self::InvalidQuery(e.to_string()),
            e @ (Error::UnknownGroupByTag(_) | Error::InvalidGroupByTag(_)) => {
                Self::InvalidGroupBy(e.to_string())
            }
            // Only the CLI replaces a Task by Markdown.
            e @ (Error::NotATask | Error::IdChanged) => Self::Failed(e.to_string()),
            Error::Io(e) => e.into(),
        }
    }
}

/// A calendar day.
#[uniffi::remote(Record)]
pub struct Day {
    pub year: u16,
    /// 1 to 12.
    pub month: u8,
    pub day: u8,
}

/// A time of day, with the UTC offset it was set in.
#[uniffi::remote(Record)]
pub struct TimeOfDay {
    pub hour: u8,
    pub minute: u8,
    /// Minutes east of UTC.
    pub offset_minutes: i16,
}

/// The day a Task is due, and the time of day if it has one; see
/// `penta_tasks::Due`. A time without a day can't be said.
#[uniffi::remote(Record)]
pub struct Due {
    pub date: Day,
    pub time: Option<TimeOfDay>,
}

/// The current instant and the zone the Device is in, which a Filter's dates
/// are judged by; see `penta_tasks::Now`.
#[uniffi::remote(Record)]
pub struct Now {
    /// Seconds since 1970-01-01T00:00:00Z.
    pub unix_seconds: i64,
    /// Minutes east of UTC at that instant.
    pub offset_minutes: i16,
}

/// How a Due date reads in a row, for the client to word; see
/// `penta_tasks::DueLabel`.
#[uniffi::remote(Record)]
pub struct DueLabel {
    pub name: DayName,
    /// The day it falls on in the Device's zone.
    pub day: Day,
    /// The Due time in the Device's zone, as `14:00`.
    pub time: Option<String>,
    pub urgency: Urgency,
}

/// What a day is called, seen from today; see `penta_tasks::DayName`.
#[uniffi::remote(Enum)]
pub enum DayName {
    Today,
    Tomorrow,
    /// Within the week ahead: named by its weekday.
    Weekday,
    /// Any other: named by its day and month.
    Date,
}

/// How pressing a Due date is; colours it.
#[uniffi::remote(Enum)]
pub enum Urgency {
    Overdue,
    Today,
    Later,
}

/// How `due` reads in a row at `now`. `offset_minutes` is the Device's zone on
/// the Due date; see `penta_tasks::Due::label`.
#[uniffi::export]
pub fn due_label(due: Due, now: Now, offset_minutes: i16) -> DueLabel {
    due.label(now, offset_minutes)
}

/// One local notification to register; see `penta_tasks::DueNotification`.
#[uniffi::remote(Record)]
pub struct DueNotification {
    /// Also the notification's id: registering one for the Task again replaces the last.
    pub task_id: String,
    pub title: String,
    pub at: NotifyAt,
}

/// When a notification comes; see `penta_tasks::NotifyAt`.
#[uniffi::remote(Enum)]
pub enum NotifyAt {
    /// This moment, in seconds since 1970-01-01T00:00:00Z, wherever the Device is.
    Instant { unix_seconds: i64 },
    /// `hour`:00 on `day` by the Device's clock, in whatever zone it is in then.
    WallClock { day: Day, hour: u8 },
}

/// An Open Task another Task is Blocked by.
#[uniffi::remote(Record)]
pub struct Blocker {
    pub id: String,
    pub title: String,
}

/// Which end of a Sort key comes first.
#[uniffi::remote(Enum)]
pub enum Direction {
    Ascending,
    Descending,
}

/// What a Sort orders by.
#[uniffi::remote(Enum)]
pub enum FilterSortKey {
    Manual,
    Priority,
    Due,
}

/// How a Filter orders its Tasks, see `penta_tasks::FilterSort`.
#[uniffi::remote(Enum)]
pub enum FilterSort {
    Manual,
    Priority(Direction),
    Due(Direction),
}

/// Every Sort key, in the order a menu lists them.
#[uniffi::export]
pub fn sort_keys() -> Vec<FilterSortKey> {
    FilterSortKey::ALL.to_vec()
}

/// The key of a Sort.
#[uniffi::export]
pub fn sort_key(sort: FilterSort) -> FilterSortKey {
    sort.key()
}

/// `sort` with another key: the same Direction if the key stays, else the
/// key's default.
#[uniffi::export]
pub fn sort_with_key(sort: FilterSort, key: FilterSortKey) -> FilterSort {
    sort.with_key(key)
}

/// A Filter: a Title and a Query, see `penta_tasks::Filter`.
#[uniffi::remote(Record)]
pub struct Filter {
    pub id: String,
    pub title: String,
    /// As the user typed it.
    pub query: String,
    pub sort: FilterSort,
    /// The Tags its Tasks are split by, in the order of the Groups, without `@`.
    pub group_by: Vec<String>,
    /// How many Open Tasks the Query matches.
    pub matches: u32,
    /// Why the stored Query can't be read; such a Filter matches nothing.
    pub error: Option<String>,
}

/// What is wrong with a Query text, and where.
#[derive(uniffi::Record)]
pub struct QueryProblem {
    /// In characters from the start of the text.
    pub position: u32,
    pub message: String,
}

/// What checking a Query text found.
#[derive(uniffi::Record)]
pub struct QueryCheck {
    /// Why it can't be read, if it can't.
    pub problem: Option<QueryProblem>,
    /// Tags it names that don't exist: allowed, but worth marking.
    pub unknown: Vec<String>,
}

/// A Tag that exists, with its Tag Color and Relevance.
#[uniffi::remote(Record)]
pub struct TagEntry {
    pub name: String,
    /// `#rrggbb`; none is Default.
    pub color: Option<String>,
    pub relevance: u64,
}

/// What a Tag field offers for the typed text.
#[uniffi::remote(Record)]
pub struct TagSuggestions {
    /// Known Tags: prefix matches, then matches anywhere, each by Relevance.
    pub matches: Vec<String>,
    /// Whether to offer "Create Tag" for the typed text.
    pub create: bool,
}

/// The Tasks a Filter shows under one heading, see `penta_tasks::Group`.
#[derive(uniffi::Record)]
pub struct ListedGroup {
    /// The Tag the Group is headed by; none for the Tasks of no Group.
    pub tag: Option<String>,
    pub tasks: Vec<ListedTask>,
}

/// A Task as the lists show it, one row of a flat list, see
/// `penta_tasks::Task` (named apart from Swift's `Task`).
#[derive(uniffi::Record)]
pub struct ListedTask {
    pub id: String,
    pub title: String,
    /// 1 (highest) to 4.
    pub priority: u8,
    /// When it is due, if it is.
    pub due: Option<Due>,
    /// Plain text; empty if none.
    pub description: String,
    /// In the order they were added, each with its Tag Color.
    pub tags: Vec<TagEntry>,
    /// The Parent's ID, if it is a Subtask.
    pub parent: Option<String>,
    /// The Parent's Title, if it is a Subtask. Only listings fill this and
    /// the Subtask counts; a Task a change returns has none.
    pub parent_title: Option<String>,
    /// How many of its direct Subtasks are still Open.
    pub open_subtasks: u32,
    /// Whether it's Blocked by any Task.
    pub blocked: bool,
    /// The Open Tasks it's Blocked by.
    pub blocked_by: Vec<Blocker>,
}

impl ListedTask {
    /// `t` with each of its Tags in the Tag Color `known` gives it.
    fn new(t: Task, known: &Tags) -> Self {
        let tags = t.tags.into_iter().map(|name| TagEntry {
            color: known.color(&name).map(str::to_owned),
            relevance: known.relevance(&name),
            name,
        });
        Self {
            id: t.id,
            title: t.title,
            priority: t.priority,
            due: t.due,
            description: t.description,
            tags: tags.collect(),
            parent: t.parent,
            parent_title: None,
            open_subtasks: 0,
            blocked: t.blocked,
            blocked_by: t.blocked_by,
        }
    }

    fn of_row(row: Row, known: &Tags) -> Self {
        Self {
            parent_title: row.parent_title,
            open_subtasks: row.open_subtasks,
            ..Self::new(row.task, known)
        }
    }
}

/// What a Shortcut sets.
#[uniffi::remote(Enum)]
pub enum ShortcutMeaning {
    Priority(u8),
    Tag(String),
    Day(Day),
    Time { hour: u8, minute: u8 },
}

/// A Shortcut in a Quick Add text, at `start..end` in UTF-16 code units.
#[uniffi::remote(Record)]
pub struct QuickShortcut {
    pub start: u32,
    pub end: u32,
    pub meaning: ShortcutMeaning,
}

/// What to suggest while the cursor is in an `@` word.
#[uniffi::remote(Record)]
pub struct TagQuery {
    pub query: String,
    pub leave_out: Vec<String>,
}

/// The text of a Title field with Shortcuts in it, see `penta_tasks::QuickAdd`.
/// One per field; the object is shared, so it locks.
#[derive(uniffi::Object)]
pub struct TaskQuickAdd(Mutex<QuickAdd>);

#[uniffi::export]
impl TaskQuickAdd {
    /// An empty text, for a new Task.
    #[uniffi::constructor]
    pub fn new() -> Self {
        Self(Mutex::new(QuickAdd::new()))
    }

    /// The text of a saved Title, for editing, with every Shortcut-like part
    /// Ignored.
    #[uniffi::constructor]
    pub fn from_title(title: String) -> Self {
        Self(Mutex::new(QuickAdd::from_title(&title)))
    }

    /// Replaces the UTF-16 range `start..end` with `with` and moves the cursor
    /// behind it.
    pub fn replace(&self, start: u32, end: u32, with: String) {
        self.lock().replace(start, end, &with);
    }

    /// Ignores the Shortcut at a UTF-16 position, keeping it as plain text.
    pub fn ignore(&self, at: u32) {
        self.lock().ignore(at);
    }

    /// Ignores every Priority Shortcut, as when the Priority is picked by hand.
    pub fn ignore_priority(&self) {
        self.lock().ignore_priority();
    }

    /// Puts the cursor at a UTF-16 position.
    pub fn move_cursor(&self, at: u32) {
        self.lock().move_cursor(at);
    }

    /// Where the cursor is, in UTF-16 code units.
    pub fn cursor(&self) -> u32 {
        self.lock().cursor()
    }

    /// A copy of the field as it is now, for work on another thread while it goes on being typed in.
    pub fn snapshot(&self) -> Arc<Self> {
        Arc::new(Self(Mutex::new(self.quick_add())))
    }

    /// The text as typed.
    pub fn text(&self) -> String {
        self.lock().text()
    }

    /// The Shortcuts to draw highlighted; `now` resolves the days they mean.
    pub fn highlights(&self, now: Now) -> Vec<QuickShortcut> {
        self.lock().highlights(now)
    }

    /// The Title to save; empty if only Shortcuts were typed.
    pub fn title(&self) -> String {
        self.lock().title()
    }

    /// The Priority to apply, if a Shortcut sets one.
    pub fn priority(&self) -> Option<u8> {
        self.lock().priority()
    }

    /// The Due date to apply, if a Shortcut sets a day.
    pub fn due(&self, now: Now) -> Option<Due> {
        self.lock().due(now)
    }

    /// The Tags to add.
    pub fn tags(&self) -> Vec<String> {
        self.lock().tags()
    }

    /// The Tags `picked` by hand, then the Tags to add that aren't among them.
    pub fn tags_with(&self, picked: Vec<String>) -> Vec<String> {
        self.lock().tags_with(picked)
    }

    /// What to suggest, if the cursor is in an `@` word.
    pub fn tag_query(&self) -> Option<TagQuery> {
        self.lock().tag_query()
    }

    /// Completes the `@` word under the cursor to `@tag `, cursor behind it.
    pub fn pick_tag(&self, tag: String) {
        self.lock().pick_tag(&tag);
    }
}

impl TaskQuickAdd {
    /// A copy of the field as it is now.
    pub(crate) fn quick_add(&self) -> QuickAdd {
        self.lock().clone()
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, QuickAdd> {
        self.0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

/// Renames a Tag on every Task, Note and Bookmark, keeping its Tag Color and
/// Relevance (a merge if `new` is a Tag: its Tag Color, the sum of both
/// Relevances): the Tags file first, then each Context, so that an interrupted
/// Rename leaves `old` on some Items, grey, and renaming again finishes it.
/// `InvalidTag`, changing nothing, for an unknown `old` or an invalid or
/// unchanged `new`. `notes` and `bookmarks` are the handles of a `NoteStore` and a
/// `BookmarkStore` (see `bridge`).
#[uniffi::export]
pub fn rename_tag(
    tasks: &TaskStore,
    notes: u64,
    bookmarks: u64,
    old: String,
    new: String,
) -> Result<(), TasksError> {
    let notes = bridge::object::<NoteStore>(notes);
    let bookmarks = bridge::object::<BookmarkStore>(bookmarks);
    tasks.0.rename_tag(&old, &new).map_err(|e| match e.kind() {
        std::io::ErrorKind::InvalidInput => TasksError::InvalidTag,
        _ => e.into(),
    })?;
    notes.0.rename_tag_everywhere(&old, &new)?;
    bookmarks.0.rename_tag_everywhere(&old, &new)?;
    Ok(())
}

/// The Tasks in a folder, see `penta_tasks::Tasks`.
#[derive(uniffi::Object)]
pub struct TaskStore(pub(crate) Tasks);

impl TaskStore {
    /// `task` as the lists show it.
    fn listed(&self, task: Task) -> ListedTask {
        ListedTask::new(task, &self.0.tags())
    }

    /// `rows` as the lists show them.
    fn listed_rows(&self, rows: Vec<Row>) -> Vec<ListedTask> {
        let known = self.0.tags();
        rows.into_iter()
            .map(|row| ListedTask::of_row(row, &known))
            .collect()
    }
}

#[uniffi::export]
impl TaskStore {
    /// Opens the Tasks in the folder `root`, creating it if needed.
    #[uniffi::constructor]
    pub fn open(root: String) -> Result<Self, TasksError> {
        Ok(Self(Tasks::open(root)?))
    }

    /// Keeps a PNG, JPEG, GIF, WebP, MP4 or MOV beside the Tasks; its reference. See
    /// `penta_tasks::Tasks::add_attachment`.
    pub fn add_attachment(&self, bytes: Vec<u8>) -> Result<String, TasksError> {
        Ok(self.0.add_attachment(&bytes)?)
    }

    /// Like `add_attachment`, for the file at `path`: copied, never read into memory (a long
    /// Video).
    pub fn add_attachment_file(&self, path: String) -> Result<String, TasksError> {
        Ok(self.0.add_attachment_file(Path::new(&path))?)
    }

    /// Where the Attachment a reference names is, to play it as a file; `None` if it
    /// isn't on this Device.
    pub fn attachment_file(&self, reference: String) -> Option<String> {
        let path = self.0.attachment_file(&reference)?;
        Some(path.to_string_lossy().into_owned())
    }

    /// The bytes of the Attachment a reference names.
    pub fn read_attachment(&self, reference: String) -> Result<Vec<u8>, TasksError> {
        Ok(self.0.read_attachment(&reference)?)
    }

    /// Deletes those of the Attachments that no Description shows any more. See
    /// `penta_tasks::Tasks::release_attachments`.
    pub fn release_attachments(&self, references: Vec<String>) -> Result<(), TasksError> {
        Ok(self.0.release_attachments(&references)?)
    }

    /// Moves a Subtask before its sibling `before`, or after its last sibling;
    /// its Parent stays. See `penta_tasks::Tasks::move_subtask`.
    pub fn move_subtask(
        &self,
        id: String,
        before: Option<String>,
    ) -> Result<ListedTask, TasksError> {
        Ok(self.listed(self.0.move_subtask(&id, before.as_deref())?))
    }

    /// Closes a Task as a pending change, beside those pending already. It
    /// leaves the lists, but nothing is Deleted until `commit`; `revert` takes
    /// every pending one back.
    pub fn close(&self, id: String) -> Result<(), TasksError> {
        Ok(self.0.close(&id)?)
    }

    /// Drops the pending Closes, leaving no trace.
    pub fn revert(&self) {
        self.0.revert();
    }

    /// Deletes the files of the pending Closes.
    pub fn commit(&self) -> Result<(), TasksError> {
        Ok(self.0.commit()?)
    }

    /// Creates a Task in one write, refusing an empty Title, an invalid Tag or
    /// an impossible Due date; see `penta_tasks::NewTask`.
    #[uniffi::method(default(due = None, description = ""))]
    pub fn create(
        &self,
        title: String,
        priority: u8,
        tags: Vec<String>,
        due: Option<Due>,
        description: String,
    ) -> Result<ListedTask, TasksError> {
        Ok(self.listed(self.0.create(NewTask {
            priority,
            tags,
            due,
            description,
            ..NewTask::titled(title)
        })?))
    }

    /// `create` for a Subtask under a Task; it starts with its Parent's Tags.
    #[uniffi::method(default(due = None, description = ""))]
    pub fn create_subtask(
        &self,
        parent: String,
        title: String,
        priority: u8,
        tags: Vec<String>,
        due: Option<Due>,
        description: String,
    ) -> Result<ListedTask, TasksError> {
        Ok(self.listed(self.0.create(NewTask {
            priority,
            tags,
            due,
            description,
            parent: Some(parent),
            ..NewTask::titled(title)
        })?))
    }

    /// Quick Add for a new Task in the Filter `filter`, starting with the Tags
    /// it needs to stay there; empty for none.
    pub fn new_quick_add(&self, filter: Option<String>) -> Result<TaskQuickAdd, TasksError> {
        let quick_add = self.0.new_quick_add(filter.as_deref())?;
        Ok(TaskQuickAdd(Mutex::new(quick_add)))
    }

    /// The Filter to show an Open Task in: `preferred` if it shows it, else the
    /// first that does; none if none does.
    pub fn filter_showing(
        &self,
        task: String,
        preferred: Option<String>,
        now: Now,
    ) -> Result<Option<String>, TasksError> {
        Ok(self.0.filter_showing(&task, preferred.as_deref(), now)?)
    }

    /// Sets a Task's Title, Description, Priority, Tags and Due date to exactly
    /// these, in one write; an empty Title keeps the saved one and no Due date
    /// clears it. Refuses an invalid Tag or Due date, saving nothing.
    pub fn edit(
        &self,
        id: String,
        title: String,
        description: String,
        priority: u8,
        tags: Vec<String>,
        due: Option<Due>,
    ) -> Result<ListedTask, TasksError> {
        Ok(self.listed(
            self.0
                .edit(&id, &title, &description, priority, &tags, due)?,
        ))
    }

    /// Adds a Tag to a Task, refusing an invalid one.
    pub fn add_tag(&self, id: String, tag: String) -> Result<ListedTask, TasksError> {
        Ok(self.listed(self.0.add_tag(&id, &tag)?))
    }

    /// Adds a Tag to a Task if it lacks it, else removes it; refuses an invalid
    /// one.
    pub fn toggle_tag(&self, id: String, tag: String) -> Result<ListedTask, TasksError> {
        Ok(self.listed(self.0.toggle_tag(&id, &tag)?))
    }

    /// Sets only the Priority of a Task.
    pub fn set_priority(&self, id: String, priority: u8) -> Result<ListedTask, TasksError> {
        Ok(self.listed(self.0.set_priority(&id, priority)?))
    }

    /// Makes a Task Blocked by exactly these Tasks, in one write. Refuses the
    /// whole change if a new Blocker is the Task itself, its Parent, its
    /// Subtask or makes a loop; Blockers that no longer exist are dropped.
    pub fn set_blocked_by(
        &self,
        id: String,
        blockers: Vec<String>,
    ) -> Result<ListedTask, TasksError> {
        Ok(self.listed(self.0.set_blocked_by(&id, &blockers)?))
    }

    /// The Open Tasks of both lists a Task could be Blocked by: the ones
    /// `set_blocked_by` accepts, minus its current Blockers.
    pub fn blocker_candidates(&self, id: String) -> Result<Vec<ListedTask>, TasksError> {
        Ok(self.listed_rows(self.0.blocker_candidates(&id)?))
    }

    /// What a Tag field offers for the typed `query`, leaving out the Tags the
    /// Task already has: known Tags starting with it, then containing it, and
    /// whether to offer Create.
    pub fn suggest_tags(
        &self,
        query: String,
        leave_out: Vec<String>,
    ) -> Result<TagSuggestions, TasksError> {
        Ok(self.0.suggest_tags(&query, &leave_out)?)
    }

    /// Gives a Tag its Tag Color (`#rrggbb`), or Default for none.
    pub fn set_tag_color(&self, tag: String, color: Option<String>) -> Result<(), TasksError> {
        Ok(self.0.set_tag_color(&tag, color.as_deref())?)
    }

    /// Deletes a Tag: Removes it from every Item, Open or Closed, and every
    /// Filter's Group by, then forgets it and its Tag Color. An interrupted
    /// Delete can just be repeated.
    pub fn delete_tag(&self, tag: String) -> Result<(), TasksError> {
        Ok(self.0.delete_tag(&tag)?)
    }

    /// Resets a Tag's Relevance to 0.
    pub fn reset_tag_relevance(&self, tag: String) -> Result<(), TasksError> {
        Ok(self.0.reset_tag_relevance(&tag)?)
    }

    /// Every known Tag with its Tag Color and Relevance, by Relevance.
    pub fn tags(&self) -> Vec<TagEntry> {
        self.0.tags().list()
    }

    /// Every Open Task, Subtasks included, in the order of All Tasks.
    pub fn tasks(&self) -> Result<Vec<ListedTask>, TasksError> {
        Ok(self.listed_rows(self.0.rows()?))
    }

    /// The Open Task `id` as the lists show it; none if it is Closed or gone.
    pub fn task(&self, id: String) -> Result<Option<ListedTask>, TasksError> {
        Ok(self
            .listed_rows(self.0.row(&id)?.into_iter().collect())
            .pop())
    }

    /// The notifications to register for the Open Tasks' Due dates at `now`,
    /// soonest first, at most 64; replace whatever was registered.
    pub fn notifications(&self, now: Now) -> Result<Vec<DueNotification>, TasksError> {
        Ok(self.0.notifications(now)?)
    }

    /// Creates a Filter at the end of the Filters list, refusing an empty
    /// Title, a Query that can't be read or a Group by that isn't a list of
    /// existing Tags (`@work @private`).
    pub fn create_filter(
        &self,
        title: String,
        query: String,
        group_by: String,
        now: Now,
    ) -> Result<Filter, TasksError> {
        Ok(self.0.create_filter(&title, &query, &group_by, now)?)
    }

    /// Changes a Filter's Title, Query and Group by, refusing what
    /// `create_filter` does.
    pub fn edit_filter(
        &self,
        id: String,
        title: String,
        query: String,
        group_by: String,
        now: Now,
    ) -> Result<Filter, TasksError> {
        Ok(self.0.edit_filter(&id, &title, &query, &group_by, now)?)
    }

    /// Moves a Filter before another, or to the end of the Filters list.
    pub fn move_filter(&self, id: String, before: Option<String>) -> Result<(), TasksError> {
        Ok(self.0.move_filter(&id, before.as_deref())?)
    }

    /// Deletes a Filter; no Task changes.
    pub fn delete_filter(&self, id: String) -> Result<(), TasksError> {
        Ok(self.0.delete_filter(&id)?)
    }

    /// Every Filter with its match count, in the Filters list's order.
    pub fn filters(&self, now: Now) -> Result<Vec<Filter>, TasksError> {
        Ok(self.0.filters(now)?)
    }

    /// A Filter's Groups in display order, each with the Open Tasks it shows.
    pub fn filter_groups(&self, id: String, now: Now) -> Result<Vec<ListedGroup>, TasksError> {
        Ok(self
            .0
            .filter_groups(&id, now)?
            .into_iter()
            .map(|g| ListedGroup {
                tag: g.tag,
                tasks: self.listed_rows(g.rows),
            })
            .collect())
    }

    /// Moves a Task before another in a Group of a Filter (none: among the Tasks
    /// without a Group), or to its end. Only that Group's order changes.
    pub fn move_in_filter(
        &self,
        id: String,
        group: Option<String>,
        task: String,
        before: Option<String>,
        now: Now,
    ) -> Result<(), TasksError> {
        Ok(self
            .0
            .move_in_filter(&id, group.as_deref(), &task, before.as_deref(), now)?)
    }

    /// Makes a Task a Subtask of another it was dropped onto in a Group of a
    /// Filter; in Manual order it moves just below its new Parent's Subtasks.
    pub fn make_subtask_in_filter(
        &self,
        id: String,
        group: Option<String>,
        task: String,
        parent: String,
        now: Now,
    ) -> Result<(), TasksError> {
        Ok(self
            .0
            .make_subtask_in_filter(&id, group.as_deref(), &task, &parent, now)?)
    }

    /// Sorts a Filter; Manual keeps the order shown, a Sort key from
    /// Manual discards it. No Task changes.
    pub fn set_sort(&self, id: String, sort: FilterSort, now: Now) -> Result<(), TasksError> {
        Ok(self.0.set_sort(&id, sort, now)?)
    }

    /// Checks a Query text without saving: what is wrong with it, or which of
    /// its Tags don't exist.
    pub fn check_query(&self, text: String) -> QueryCheck {
        match self.0.check_query(&text) {
            Ok(unknown) => QueryCheck {
                problem: None,
                unknown,
            },
            Err(e) => QueryCheck {
                problem: Some(QueryProblem {
                    position: u32::try_from(e.position).unwrap_or(u32::MAX),
                    message: e.message,
                }),
                unknown: Vec::new(),
            },
        }
    }

    /// Checks a Group-by text without saving: why it can't be saved, if it
    /// can't.
    pub fn check_group_by(&self, text: String) -> Option<String> {
        self.0.check_group_by(&text).err().map(|e| e.to_string())
    }

    /// The known Tags to suggest for the Tag being typed at the end of a Query;
    /// none if it doesn't end in one. Picking one gives `complete_tag`.
    pub fn suggest_query_tags(&self, text: String) -> Result<Vec<String>, TasksError> {
        Ok(self.0.suggest_query_tags(&text)?)
    }

    /// `suggest_query_tags` for a Group-by text, without the Tags it lists
    /// already.
    pub fn suggest_group_by_tags(&self, text: String) -> Result<Vec<String>, TasksError> {
        Ok(self.0.suggest_group_by_tags(&text)?)
    }

    /// The direct Subtasks of an Open Task, in either list: Open or pending
    /// Done, in their manual order.
    pub fn subtasks(&self, parent: String) -> Result<Vec<ListedTask>, TasksError> {
        Ok(self.listed_rows(self.0.subtasks(&parent)?))
    }
}

/// `text` as a Query may be typed: lowercase, without what neither a Tag nor
/// the Query syntax can hold.
#[uniffi::export]
pub fn typed_query(text: String) -> String {
    penta_tasks::typed_query(&text)
}

/// The Query or Group-by `text` with the Tag being typed at its end completed
/// to `tag`.
#[uniffi::export]
pub fn complete_tag(text: String, tag: String) -> String {
    penta_tasks::complete_tag(&text, &tag)
}

/// `text` without the characters a Tag can never contain, to refuse them as
/// they are typed.
#[uniffi::export]
pub fn strip_forbidden_tag_characters(text: String) -> String {
    penta_base::tag::strip_forbidden(&text)
}

/// Whether `tag` is a complete, valid Tag.
#[uniffi::export]
pub fn is_valid_tag(tag: String) -> bool {
    penta_base::tag::is_valid(&tag)
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: Now = Now {
        unix_seconds: 0,
        offset_minutes: 0,
    };

    fn colors(task: &ListedTask) -> Vec<(&str, Option<&str>)> {
        let tags = task.tags.iter();
        tags.map(|t| (t.name.as_str(), t.color.as_deref()))
            .collect()
    }

    #[test]
    fn a_snapshot_of_the_field_does_not_follow_it() {
        let field = TaskQuickAdd::new();
        field.replace(0, 0, "buy p1".into());
        let snapshot = field.snapshot();
        field.replace(0, 6, "sell".into());
        assert_eq!(
            (snapshot.text().as_str(), snapshot.priority()),
            ("buy p1", Some(1))
        );
    }

    #[test]
    fn listed_tasks_carry_their_tags_in_their_tag_colors() {
        let dir = std::env::temp_dir().join(format!("penta-bindings-{}", std::process::id()));
        let path = |name: &str| dir.join(name).to_string_lossy().into_owned();
        let store = TaskStore::open(path("Tasks")).unwrap();
        let task = store
            .create("t".into(), 4, vec![], None, String::new())
            .unwrap();
        store.add_tag(task.id.clone(), "home".into()).unwrap();
        let task = store.add_tag(task.id, "work".into()).unwrap();
        assert_eq!(colors(&task), [("home", None), ("work", None)]);

        store
            .set_tag_color("work".into(), Some("#d0021b".into()))
            .unwrap();
        let listed = store.tasks().unwrap();
        assert_eq!(
            colors(&listed[0]),
            [("home", None), ("work", Some("#d0021b"))]
        );

        store.set_tag_color("work".into(), None).unwrap();
        assert_eq!(colors(&store.tasks().unwrap()[0])[1], ("work", None));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn deleting_a_tag_removes_it_from_every_task_and_forgets_it() {
        let dir = std::env::temp_dir().join(format!("penta-bindings-del-{}", std::process::id()));
        let path = |name: &str| dir.join(name).to_string_lossy().into_owned();
        let store = TaskStore::open(path("Tasks")).unwrap();
        let task = store
            .create("t".into(), 4, vec![], None, String::new())
            .unwrap();
        store.add_tag(task.id.clone(), "home".into()).unwrap();
        store.add_tag(task.id, "work".into()).unwrap();
        store
            .set_tag_color("work".into(), Some("#d0021b".into()))
            .unwrap();

        store.delete_tag("work".into()).unwrap();

        let listed = store.tasks().unwrap();
        assert_eq!(colors(&listed[0]), [("home", None)]);
        let names: Vec<_> = store.tags().into_iter().map(|t| t.name).collect();
        assert_eq!(names, ["home"]);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn one_rename_reaches_tasks_notes_and_bookmarks_keeping_the_tag_color_and_refuses_bad_input() {
        let dir = std::env::temp_dir().join(format!("penta-bindings-ren-{}", std::process::id()));
        let path = |name: &str| dir.join(name).to_string_lossy().into_owned();
        let store = TaskStore::open(path("Tasks")).unwrap();
        let notes = std::sync::Arc::new(NoteStore::open(&path("Notes")).unwrap());
        let lent = bridge::Lent::new(&notes);
        let bookmarks = std::sync::Arc::new(BookmarkStore::open(&path("Bookmarks")).unwrap());
        let lent_bookmarks = bridge::Lent::new(&bookmarks);
        let task = store
            .create(
                "t".into(),
                4,
                vec!["home".into(), "wrok".into()],
                None,
                String::new(),
            )
            .unwrap();
        let note = notes.0.create(&["wrok".into()]).unwrap();
        let bookmark = bookmarks
            .0
            .save(
                "https://a.test/1",
                &Default::default(),
                "",
                &["wrok".into(), "home".into()],
                None,
                &Default::default(),
            )
            .unwrap()
            .bookmark;
        store
            .set_tag_color("wrok".into(), Some("#d0021b".into()))
            .unwrap();

        rename_tag(
            &store,
            lent.handle(),
            lent_bookmarks.handle(),
            "wrok".into(),
            "work".into(),
        )
        .unwrap();

        let listed = store.tasks().unwrap();
        assert_eq!(listed[0].id, task.id);
        assert_eq!(
            colors(&listed[0]),
            [("home", None), ("work", Some("#d0021b"))]
        );
        assert_eq!(notes.0.read(&note.id).unwrap().tags, ["work"]);
        assert_eq!(
            bookmarks.0.read(&bookmark.id).unwrap().tags,
            ["work", "home"]
        );
        for (old, new) in [("wrok", "x"), ("work", "Bad"), ("work", "work")] {
            let refused = rename_tag(
                &store,
                lent.handle(),
                lent_bookmarks.handle(),
                old.into(),
                new.into(),
            );
            assert!(
                matches!(refused, Err(TasksError::InvalidTag)),
                "{old} {new}"
            );
        }
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn one_rename_onto_a_known_tag_merges_it_in_every_context() {
        let dir = std::env::temp_dir().join(format!("penta-bindings-merge-{}", std::process::id()));
        let path = |name: &str| dir.join(name).to_string_lossy().into_owned();
        let store = TaskStore::open(path("Tasks")).unwrap();
        let notes = std::sync::Arc::new(NoteStore::open(&path("Notes")).unwrap());
        let lent = bridge::Lent::new(&notes);
        let bookmarks = std::sync::Arc::new(BookmarkStore::open(&path("Bookmarks")).unwrap());
        let lent_bookmarks = bridge::Lent::new(&bookmarks);
        store
            .create(
                "t".into(),
                4,
                vec!["wrok".into(), "work".into()],
                None,
                String::new(),
            )
            .unwrap();
        let note = notes.0.create(&["wrok".into(), "work".into()]).unwrap();
        store
            .set_tag_color("work".into(), Some("#00ff00".into()))
            .unwrap();

        rename_tag(
            &store,
            lent.handle(),
            lent_bookmarks.handle(),
            "wrok".into(),
            "work".into(),
        )
        .unwrap();

        assert_eq!(
            colors(&store.tasks().unwrap()[0]),
            [("work", Some("#00ff00"))]
        );
        assert_eq!(notes.0.read(&note.id).unwrap().tags, ["work"]);
        let tags = store.tags();
        assert_eq!(tags.len(), 1);
        assert_eq!(tags[0].relevance, 4); // both Items' Tags, summed
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_filter_lists_its_tasks_as_listed_tasks_and_a_query_is_checked() {
        let dir =
            std::env::temp_dir().join(format!("penta-bindings-filter-{}", std::process::id()));
        let path = |name: &str| dir.join(name).to_string_lossy().into_owned();
        let store = TaskStore::open(path("Tasks")).unwrap();
        store
            .create("t".into(), 4, vec!["work".into()], None, String::new())
            .unwrap();
        store
            .create("u".into(), 4, vec![], None, String::new())
            .unwrap();
        let filter = store
            .create_filter("Work".into(), "@work".into(), String::new(), NOW)
            .unwrap();
        let tasks = store
            .filter_groups(filter.id.clone(), NOW)
            .unwrap()
            .remove(0)
            .tasks;
        assert_eq!(tasks.len(), 1);
        assert_eq!(tasks[0].title, "t");
        assert!(matches!(
            store.create_filter("Work".into(), "@work &".into(), String::new(), NOW),
            Err(TasksError::InvalidQuery(_))
        ));
        let other = store
            .create_filter("Other".into(), "@x".into(), String::new(), NOW)
            .unwrap();
        let edited = store
            .edit_filter(
                other.id.clone(),
                "Home".into(),
                "@work".into(),
                String::new(),
                NOW,
            )
            .unwrap();
        assert_eq!(edited.matches, 1);
        assert!(matches!(
            store.edit_filter(
                other.id.clone(),
                "Home".into(),
                "@work".into(),
                "@nope".into(),
                NOW
            ),
            Err(TasksError::InvalidGroupBy(_))
        ));
        assert!(store.check_group_by("@work".into()).is_none());
        assert!(store.check_group_by("@nope".into()).is_some());
        let grouped = (store.edit_filter(
            other.id.clone(),
            "Home".into(),
            "*".into(),
            "@work".into(),
            NOW,
        ))
        .unwrap();
        assert_eq!(grouped.group_by, ["work"]);
        let groups = store.filter_groups(other.id.clone(), NOW).unwrap();
        assert_eq!(groups[1].tag.as_deref(), Some("work"));
        store
            .edit_filter(
                other.id.clone(),
                "Home".into(),
                "@work".into(),
                String::new(),
                NOW,
            )
            .unwrap();
        store.move_filter(other.id.clone(), None).unwrap();
        store
            .move_filter(other.id.clone(), Some(filter.id.clone()))
            .unwrap();
        assert_eq!(store.filters(NOW).unwrap()[0].title, "Home");
        let first = store
            .create("a".into(), 4, vec!["work".into()], None, String::new())
            .unwrap();
        store
            .create("b".into(), 4, vec!["work".into()], None, String::new())
            .unwrap();
        store
            .move_in_filter(filter.id.clone(), None, first.id.clone(), None, NOW)
            .unwrap();
        let order: Vec<String> = (store
            .filter_groups(filter.id.clone(), NOW)
            .unwrap()
            .remove(0)
            .tasks
            .into_iter())
        .map(|t| t.title)
        .collect();
        assert_eq!(order.last().map(String::as_str), Some("a"));
        store.delete_filter(other.id).unwrap();
        assert_eq!(store.filters(NOW).unwrap().len(), 1);
        assert_eq!(store.tasks().unwrap().len(), 4);

        let problem = store.check_query("@a & (".into()).problem.unwrap();
        assert_eq!(
            (problem.position, problem.message.as_str()),
            (6, "Expected @tag, due, ! or (")
        );
        let checked = store.check_query("@work | !@b".into());
        assert!(checked.problem.is_none());
        assert_eq!(checked.unknown, ["b"]);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
