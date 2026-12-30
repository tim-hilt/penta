//! The Tasks surface of the wasm exports, mirroring `crates/bindings/src/tasks.rs`.
//!
//! The browser's storage is asynchronous, so the store works on files in
//! memory: the client hands in the files it has saved when opening, and after
//! each change saves the files `take_changes` names.

use crate::bookmarks::BookmarkStore;
use crate::bridge;
use crate::notes::NoteStore;
use penta_tasks::{
    Due, Error as TasksError, Files, FilterSort, MemoryFiles, NewTask, QuickAdd, Row,
    ShortcutMeaning, Tasks,
};
use std::path::Path;
use std::sync::Arc;
use wasm_bindgen::prelude::*;

mirror_enum!(
    /// What a Sort orders by.
    FilterSortKey in penta_tasks::FilterSortKey { Manual, Priority, Due }
);

mirror_enum!(
    /// Which end of a Sort key comes first.
    Direction in penta_tasks::Direction { Ascending, Descending }
);

mirror_enum!(
    /// What a day is called, seen from today: `Weekday` within the week ahead,
    /// `Date` for any other.
    DayName in penta_tasks::DayName { Today, Tomorrow, Weekday, Date }
);

mirror_enum!(
    /// How pressing a Due date is; colours it.
    Urgency in penta_tasks::Urgency { Overdue, Today, Later }
);

record!(
    /// How a Due date reads in a row, for the client to word; see
    /// `penta_tasks::DueLabel`.
    pub struct DueLabel {
        pub name: DayName,
        /// The day it falls on in the browser's zone, in days since 1970-01-01.
        pub day: i32,
        /// The Due time in the browser's zone, as `14:00`.
        pub time: Option<String>,
        pub urgency: Urgency,
    }
);

/// How `due` (as `ListedTask.due` has it) reads in a row at the instant
/// `seconds` in a zone `offset_minutes` east of UTC, which is
/// `due_offset_minutes` on the Due date; none if `due` is no Due date.
#[wasm_bindgen(js_name = dueLabel)]
pub fn due_label(
    due: &str,
    seconds: f64,
    offset_minutes: i16,
    due_offset_minutes: i16,
) -> Option<DueLabel> {
    let label = Due::parse(due)?.label(now(seconds, offset_minutes), due_offset_minutes);
    Some(DueLabel {
        name: label.name.into(),
        day: label.day.epoch_days() as i32,
        time: label.time,
        urgency: label.urgency.into(),
    })
}

/// Every Sort key, in the order a menu lists them.
#[wasm_bindgen(js_name = sortKeys)]
pub fn sort_keys() -> Vec<FilterSortKey> {
    penta_tasks::FilterSortKey::ALL
        .into_iter()
        .map(Into::into)
        .collect()
}

record!(
    /// An Open Task another Task is Blocked by.
    pub struct Blocker {
        pub id: String,
        pub title: String,
    }
);

/// The client's instant, in seconds, and zone, in minutes east of UTC, which a
/// Filter's dates are judged by.
fn now(seconds: f64, offset_minutes: i16) -> penta_tasks::Now {
    penta_tasks::Now {
        // Whole seconds; the cast saturates.
        unix_seconds: seconds.floor() as i64,
        offset_minutes,
    }
}

record!(
    /// A Filter: a Title and a Query, see `penta_tasks::Filter`.
    pub struct Filter {
        pub id: String,
        pub title: String,
        /// As the user typed it.
        pub query: String,
        /// What the Filter is Sorted by.
        #[wasm_bindgen(js_name = sortKey)]
        pub sort_key: FilterSortKey,
        /// Which end of the key comes first; none for Manual.
        #[wasm_bindgen(js_name = sortDirection)]
        pub sort_direction: Option<Direction>,
        /// The Tags its Tasks are split by, typed as `@work @private`; empty if
        /// it isn't Grouped.
        #[wasm_bindgen(js_name = groupBy)]
        pub group_by: String,
        /// How many Open Tasks the Query matches.
        pub matches: u32,
        /// Why the stored Query can't be read; such a Filter matches nothing.
        pub error: Option<String>,
    }
);

impl From<penta_tasks::Filter> for Filter {
    fn from(f: penta_tasks::Filter) -> Self {
        Self {
            id: f.id,
            title: f.title,
            query: f.query,
            sort_key: f.sort.key().into(),
            sort_direction: match f.sort {
                FilterSort::Manual => None,
                FilterSort::Priority(direction) | FilterSort::Due(direction) => {
                    Some(direction.into())
                }
            },
            group_by: (f.group_by.iter())
                .map(|tag| format!("@{tag}"))
                .collect::<Vec<_>>()
                .join(" "),
            matches: f.matches,
            error: f.error,
        }
    }
}

record!(
    /// What is wrong with a Query text, and where.
    #[derive(Clone)]
    pub struct QueryProblem {
        /// In characters from the start of the text.
        pub position: u32,
        pub message: String,
    }
);

record!(
    /// What checking a Query text found.
    pub struct QueryCheck {
        /// Why it can't be read, if it can't.
        pub problem: Option<QueryProblem>,
        /// Tags it names that don't exist: allowed, but worth marking.
        pub unknown: Vec<String>,
    }
);

record!(
    /// A Tag that exists, with its Tag Color and Relevance.
    #[derive(Clone)]
    pub struct TagEntry {
        pub name: String,
        /// `#rrggbb`; none is Default.
        pub color: Option<String>,
        /// A JavaScript number, not a BigInt.
        pub relevance: f64,
    }
);

impl From<penta_base::tags::Entry> for TagEntry {
    fn from(e: penta_base::tags::Entry) -> Self {
        Self {
            name: e.name,
            color: e.color,
            relevance: e.relevance as f64,
        }
    }
}

record!(
    /// What a Tag field offers for the typed text.
    pub struct TagSuggestions {
        /// Known Tags: prefix matches, then matches anywhere, each sorted.
        pub matches: Vec<String>,
        /// Whether to offer "Create Tag" for the typed text.
        pub create: bool,
    }
);

record!(
    /// A Shortcut in a Quick Add text, at `start..end` in UTF-16 code units. It
    /// sets a Priority, adds a Tag, or sets a day or a time of day; one of them.
    pub struct QuickShortcut {
        pub start: u32,
        pub end: u32,
        /// The Priority it sets, 1 to 4.
        pub priority: Option<u8>,
        /// The Tag it adds, without the `@`.
        pub tag: Option<String>,
        /// The day it sets, as `2025-06-03`.
        pub day: Option<String>,
        /// The Due time it sets, as `14:00`.
        pub time: Option<String>,
    }
);

record!(
    /// What to suggest while the cursor is in an `@` word.
    pub struct TagQuery {
        /// The word after its `@`; empty for a lone `@`.
        pub query: String,
        /// Tags typed as Shortcuts in other words, which need no suggesting again.
        #[wasm_bindgen(js_name = leaveOut)]
        pub leave_out: Vec<String>,
    }
);

/// The text of a Title field with Shortcuts in it, see `penta_tasks::QuickAdd`.
/// One per field.
#[wasm_bindgen]
pub struct TaskQuickAdd(pub(crate) QuickAdd);

#[wasm_bindgen]
impl TaskQuickAdd {
    /// An empty text, for a new Task.
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        Self(QuickAdd::new())
    }

    /// The text of a saved Title, for editing, with every Shortcut-like part
    /// Ignored.
    #[wasm_bindgen(js_name = fromTitle)]
    pub fn from_title(title: &str) -> Self {
        Self(QuickAdd::from_title(title))
    }

    /// Replaces the UTF-16 range `start..end` with `with` and moves the cursor
    /// behind it.
    pub fn replace(&mut self, start: u32, end: u32, with: &str) {
        self.0.replace(start, end, with);
    }

    /// Ignores the Shortcut at a UTF-16 position, keeping it as plain text.
    pub fn ignore(&mut self, at: u32) {
        self.0.ignore(at);
    }

    /// Ignores every Priority Shortcut, as when the Priority is picked by hand.
    #[wasm_bindgen(js_name = ignorePriority)]
    pub fn ignore_priority(&mut self) {
        self.0.ignore_priority();
    }

    /// Puts the cursor at a UTF-16 position.
    #[wasm_bindgen(js_name = moveCursor)]
    pub fn move_cursor(&mut self, at: u32) {
        self.0.move_cursor(at);
    }

    /// Where the cursor is, in UTF-16 code units.
    pub fn cursor(&self) -> u32 {
        self.0.cursor()
    }

    /// The text as typed.
    pub fn text(&self) -> String {
        self.0.text()
    }

    /// The Shortcuts to draw highlighted.
    pub fn highlights(&self, seconds: f64, offset_minutes: i16) -> Vec<QuickShortcut> {
        let found = self.0.highlights(now(seconds, offset_minutes)).into_iter();
        found
            .map(|s| {
                let mut shortcut = QuickShortcut {
                    start: s.start,
                    end: s.end,
                    priority: None,
                    tag: None,
                    day: None,
                    time: None,
                };
                match s.meaning {
                    ShortcutMeaning::Priority(p) => shortcut.priority = Some(p),
                    ShortcutMeaning::Tag(t) => shortcut.tag = Some(t),
                    ShortcutMeaning::Day(date) => {
                        shortcut.day = Some(Due { date, time: None }.to_string());
                    }
                    ShortcutMeaning::Time { hour, minute } => {
                        shortcut.time = Some(format!("{hour:02}:{minute:02}"));
                    }
                }
                shortcut
            })
            .collect()
    }

    /// The Title to save; empty if only Shortcuts were typed.
    pub fn title(&self) -> String {
        self.0.title()
    }

    /// The Priority to apply, if a Shortcut sets one.
    pub fn priority(&self) -> Option<u8> {
        self.0.priority()
    }

    /// The Due date to apply, as in a Task's file, if a Shortcut sets a day.
    pub fn due(&self, seconds: f64, offset_minutes: i16) -> Option<String> {
        self.0
            .due(now(seconds, offset_minutes))
            .map(|due| due.to_string())
    }

    /// The Tags to add.
    pub fn tags(&self) -> Vec<String> {
        self.0.tags()
    }

    /// The Tags `picked` by hand, then the Tags to add that aren't among them.
    #[wasm_bindgen(js_name = tagsWith)]
    pub fn tags_with(&self, picked: Vec<String>) -> Vec<String> {
        self.0.tags_with(picked)
    }

    /// What to suggest, if the cursor is in an `@` word.
    #[wasm_bindgen(js_name = tagQuery)]
    pub fn tag_query(&self) -> Option<TagQuery> {
        self.0.tag_query().map(|q| TagQuery {
            query: q.query,
            leave_out: q.leave_out,
        })
    }

    /// Completes the `@` word under the cursor to `@tag `, cursor behind it.
    #[wasm_bindgen(js_name = pickTag)]
    pub fn pick_tag(&mut self, tag: &str) {
        self.0.pick_tag(tag);
    }
}

impl Default for TaskQuickAdd {
    fn default() -> Self {
        Self::new()
    }
}

/// The Tasks a Filter shows under one heading.
#[wasm_bindgen(getter_with_clone)]
pub struct ListedGroup {
    /// The Tag the Group is headed by; none for the Tasks of no Group.
    #[wasm_bindgen(readonly)]
    pub tag: Option<String>,
    tasks: Vec<ListedTask>,
}

#[wasm_bindgen]
impl ListedGroup {
    /// The Tasks shown, handed over once (a second call gets none).
    #[wasm_bindgen(js_name = takeTasks)]
    pub fn take_tasks(&mut self) -> Vec<ListedTask> {
        std::mem::take(&mut self.tasks)
    }
}

/// A Task as the lists show it, one row of a flat list.
#[wasm_bindgen(getter_with_clone)]
pub struct ListedTask {
    #[wasm_bindgen(readonly)]
    pub id: String,
    #[wasm_bindgen(readonly)]
    pub title: String,
    /// 1 (highest) to 4.
    #[wasm_bindgen(readonly)]
    pub priority: u8,
    /// When it is due, as `2025-06-03` or `2025-06-03T14:00+02:00`.
    #[wasm_bindgen(readonly)]
    pub due: Option<String>,
    /// Plain text; empty if none.
    #[wasm_bindgen(readonly)]
    pub description: String,
    /// The Parent's ID, if it is a Subtask.
    #[wasm_bindgen(readonly)]
    pub parent: Option<String>,
    /// The Parent's Title, if it is a Subtask.
    #[wasm_bindgen(readonly, js_name = parentTitle)]
    pub parent_title: Option<String>,
    /// How many of its direct Subtasks are still Open.
    #[wasm_bindgen(readonly, js_name = openSubtasks)]
    pub open_subtasks: u32,
    /// Whether it's Blocked by any Task.
    #[wasm_bindgen(readonly)]
    pub blocked: bool,
    blocked_by: Vec<penta_tasks::Blocker>,
    tags: Vec<TagEntry>,
}

#[wasm_bindgen]
impl ListedTask {
    /// The Tags, in the order they were added, each in its Tag Color.
    pub fn tags(&self) -> Vec<TagEntry> {
        self.tags.clone()
    }

    /// The Open Tasks it's Blocked by.
    #[wasm_bindgen(js_name = blockedBy)]
    pub fn blocked_by(&self) -> Vec<Blocker> {
        let blockers = self.blocked_by.iter();
        blockers
            .map(|b| Blocker {
                id: b.id.clone(),
                title: b.title.clone(),
            })
            .collect()
    }
}

impl ListedTask {
    /// `row` with each of its Tags in the Tag Color `known` gives it.
    fn new(row: Row, known: &penta_base::tags::Tags) -> Self {
        let t = row.task;
        let tags = t.tags.into_iter().map(|name| TagEntry {
            color: known.color(&name).map(str::to_owned),
            relevance: known.relevance(&name) as f64,
            name,
        });
        Self {
            tags: tags.collect(),
            id: t.id,
            title: t.title,
            priority: t.priority,
            due: t.due.map(|d| d.to_string()),
            description: t.description,
            parent: t.parent,
            parent_title: row.parent_title,
            open_subtasks: row.open_subtasks,
            blocked: t.blocked,
            blocked_by: t.blocked_by,
        }
    }
}

/// Renames a Tag on every Task, Note and Bookmark, keeping its Tag Color and
/// Relevance (a merge if `new` is a Tag: its Tag Color, the sum of both
/// Relevances): the Tags file (of `tasks`) first, then each Context, so that an
/// interrupted Rename leaves `old` on some Items, grey, and renaming again
/// finishes it. Fails, changing nothing, for an unknown `old` or an invalid or
/// unchanged `new`. The Note and Bookmark stores are the handles that `bridgeHandle` gives (`bridge.rs`).
#[wasm_bindgen(js_name = renameTag)]
pub fn rename_tag(
    tasks: &TaskStore,
    notes: u32,
    bookmarks: u32,
    old: &str,
    new: &str,
) -> Result<(), JsError> {
    tasks.tasks.rename_tag(old, new).map_err(error)?;
    bridge::store::<NoteStore>(notes)
        .notes
        .rename_tag_everywhere(old, new)
        .map_err(error)?;
    bridge::store::<BookmarkStore>(bookmarks)
        .bookmarks
        .rename_tag_everywhere(old, new)
        .map_err(error)
}

/// The Tasks of this Device, see `penta_tasks::Tasks`.
#[wasm_bindgen]
pub struct TaskStore {
    files: Arc<MemoryFiles>,
    pub(crate) tasks: Tasks,
}

impl TaskStore {
    /// `rows` as the lists show them.
    fn listed(&self, rows: Vec<Row>) -> Vec<ListedTask> {
        let known = self.tasks.tags();
        rows.into_iter()
            .map(|r| ListedTask::new(r, &known))
            .collect()
    }

    /// Creates a Task, under `parent` if it has one; its Item ID.
    fn create_under(
        &self,
        parent: Option<String>,
        title: &str,
        priority: u8,
        tags: Vec<String>,
        due_date: Option<String>,
        description: Option<String>,
    ) -> Result<String, JsError> {
        let new = NewTask {
            description: description.unwrap_or_default(),
            priority,
            tags,
            due: due(due_date)?,
            parent,
            ..NewTask::titled(title)
        };
        self.tasks.create(new).map(|task| task.id).map_err(error)
    }
}

fn error(e: impl std::fmt::Display) -> JsError {
    JsError::new(&e.to_string())
}

/// The Due date `text` holds, in the form `ListedTask.due` has; none for none.
fn due(text: Option<String>) -> Result<Option<Due>, JsError> {
    text.map(|t| Due::parse(&t).ok_or_else(|| error(TasksError::InvalidDue)))
        .transpose()
}

#[wasm_bindgen]
impl TaskStore {
    /// The folder `Tasks` is kept in, in the app's storage.
    pub fn folder() -> String {
        Tasks::FOLDER.to_owned()
    }

    /// The files to load (`loadFile`), by their paths in the app's storage, `*` standing for any name.
    #[wasm_bindgen(js_name = textFiles)]
    pub fn text_files() -> Vec<String> {
        Tasks::text_files()
    }

    /// The Tasks, without any until their files are loaded.
    #[wasm_bindgen(constructor)]
    pub fn new() -> TaskStore {
        let files = Arc::new(MemoryFiles::default());
        let tasks = Tasks::open_in(files.clone(), Tasks::FOLDER);
        Self { files, tasks }
    }

    /// Puts a text file there as it is saved (one of `textFiles`); not a change.
    #[wasm_bindgen(js_name = loadFile)]
    pub fn load_file(&self, path: &str, text: String) {
        self.files.load(Path::new(path), text);
    }

    /// The paths written or removed since the last call; `file` holds what to
    /// save, none for a removed one.
    #[wasm_bindgen(js_name = takeChanges)]
    pub fn take_changes(&self) -> Vec<String> {
        let changes = self.files.take_changes();
        changes
            .into_iter()
            .map(|p| p.to_string_lossy().into_owned())
            .collect()
    }

    /// What the file at `path` holds now; none if there is no such file.
    pub fn file(&self, path: &str) -> Option<String> {
        self.files.read(Path::new(path)).ok()
    }

    /// What the file at `path` holds now, as bytes; none if there is no such file.
    #[wasm_bindgen(js_name = fileBytes)]
    pub fn file_bytes(&self, path: &str) -> Option<Vec<u8>> {
        self.files.read_bytes(Path::new(path)).ok()
    }

    /// Keeps a PNG, JPEG, GIF, WebP, MP4 or MOV beside the Tasks; its reference.
    #[wasm_bindgen(js_name = addAttachment)]
    pub fn add_attachment(&self, bytes: &[u8]) -> Result<String, JsError> {
        Ok(self.tasks.add_attachment(bytes)?)
    }

    /// Deletes those of the Attachments that no Description shows any more.
    #[wasm_bindgen(js_name = releaseAttachments)]
    pub fn release_attachments(&self, references: Vec<String>) -> Result<(), JsError> {
        Ok(self.tasks.release_attachments(&references)?)
    }

    /// Lets go of an Attachment that is saved, which the client reads itself.
    #[wasm_bindgen(js_name = unloadFile)]
    pub fn unload_file(&self, path: &str) {
        self.files.unload(Path::new(path));
    }

    /// Creates a Task in one write, refusing an empty Title, an invalid Tag or
    /// Due date; its Item ID. See `penta_tasks::NewTask`.
    pub fn create(
        &self,
        title: &str,
        priority: u8,
        tags: Vec<String>,
        due_date: Option<String>,
        description: Option<String>,
    ) -> Result<String, JsError> {
        self.create_under(None, title, priority, tags, due_date, description)
    }

    /// `create` for a Subtask under a Task; it starts with its Parent's Tags.
    #[wasm_bindgen(js_name = createSubtask)]
    pub fn create_subtask(
        &self,
        parent: String,
        title: &str,
        priority: u8,
        tags: Vec<String>,
        due_date: Option<String>,
        description: Option<String>,
    ) -> Result<String, JsError> {
        self.create_under(Some(parent), title, priority, tags, due_date, description)
    }

    /// Quick Add for a new Task in the Filter `filter`, starting with the Tags
    /// it needs to stay there; empty for none.
    #[wasm_bindgen(js_name = newQuickAdd)]
    pub fn new_quick_add(&self, filter: Option<String>) -> Result<TaskQuickAdd, JsError> {
        (self.tasks.new_quick_add(filter.as_deref()))
            .map(TaskQuickAdd)
            .map_err(error)
    }

    /// The Filter to show an Open Task in: `preferred` if it shows it, else the
    /// first that does; none if none does.
    #[wasm_bindgen(js_name = filterShowing)]
    pub fn filter_showing(
        &self,
        task: &str,
        preferred: Option<String>,
        now_seconds: f64,
        offset_minutes: i16,
    ) -> Result<Option<String>, JsError> {
        let now = now(now_seconds, offset_minutes);
        (self.tasks.filter_showing(task, preferred.as_deref(), now)).map_err(error)
    }

    /// Moves a Subtask before its sibling `before`, or after its last sibling;
    /// its Parent stays. See `penta_tasks::Tasks::move_subtask`.
    #[wasm_bindgen(js_name = moveSubtask)]
    pub fn move_subtask(&self, id: &str, before: Option<String>) -> Result<(), JsError> {
        self.tasks
            .move_subtask(id, before.as_deref())
            .map(drop)
            .map_err(error)
    }

    /// Closes a Task as a pending change, beside those pending already. It
    /// leaves the lists, but nothing is Deleted until `commit`; `revert` takes
    /// every pending one back.
    pub fn close(&self, id: &str) -> Result<(), JsError> {
        self.tasks.close(id).map_err(error)
    }

    /// Drops the pending Closes, leaving no trace.
    pub fn revert(&self) {
        self.tasks.revert();
    }

    /// Deletes the files of the pending Closes.
    pub fn commit(&self) -> Result<(), JsError> {
        self.tasks.commit().map_err(error)
    }

    /// Makes a Task Blocked by exactly these Tasks, in one write. Refuses the
    /// whole change if a new Blocker is the Task itself, its Parent, its
    /// Subtask or makes a loop; Blockers that no longer exist are dropped.
    #[wasm_bindgen(js_name = setBlockedBy)]
    pub fn set_blocked_by(&self, id: &str, blockers: Vec<String>) -> Result<(), JsError> {
        self.tasks
            .set_blocked_by(id, &blockers)
            .map(drop)
            .map_err(error)
    }

    /// The Open Tasks of both lists a Task could be Blocked by: the ones
    /// `setBlockedBy` accepts, minus its current Blockers.
    #[wasm_bindgen(js_name = blockerCandidates)]
    pub fn blocker_candidates(&self, id: &str) -> Result<Vec<ListedTask>, JsError> {
        Ok(self.listed(self.tasks.blocker_candidates(id).map_err(error)?))
    }

    /// Sets a Task's Title, Description, Priority, Tags and Due date to exactly
    /// these, in one write; an empty Title keeps the saved one and no Due date
    /// clears it. Refuses an invalid Tag or Due date, saving nothing.
    pub fn edit(
        &self,
        id: &str,
        title: &str,
        description: &str,
        priority: u8,
        tags: Vec<String>,
        due_date: Option<String>,
    ) -> Result<(), JsError> {
        self.tasks
            .edit(id, title, description, priority, &tags, due(due_date)?)
            .map(drop)
            .map_err(error)
    }

    /// Adds a Tag to a Task, refusing an invalid one.
    #[wasm_bindgen(js_name = addTag)]
    pub fn add_tag(&self, id: &str, tag: &str) -> Result<(), JsError> {
        self.tasks.add_tag(id, tag).map(drop).map_err(error)
    }

    /// Adds a Tag to a Task if it lacks it, else removes it; refuses an invalid
    /// one.
    #[wasm_bindgen(js_name = toggleTag)]
    pub fn toggle_tag(&self, id: &str, tag: &str) -> Result<(), JsError> {
        self.tasks.toggle_tag(id, tag).map(drop).map_err(error)
    }

    /// Sets only the Priority of a Task.
    #[wasm_bindgen(js_name = setPriority)]
    pub fn set_priority(&self, id: &str, priority: u8) -> Result<(), JsError> {
        self.tasks
            .set_priority(id, priority)
            .map(drop)
            .map_err(error)
    }

    /// What a Tag field offers for the typed `query`, leaving out the Tags the
    /// Task already has.
    #[wasm_bindgen(js_name = suggestTags)]
    pub fn suggest_tags(
        &self,
        query: &str,
        leave_out: Vec<String>,
    ) -> Result<TagSuggestions, JsError> {
        let found = self.tasks.suggest_tags(query, &leave_out).map_err(error)?;
        Ok(TagSuggestions {
            matches: found.matches,
            create: found.create,
        })
    }

    /// Resets a Tag's Relevance to 0.
    #[wasm_bindgen(js_name = resetTagRelevance)]
    pub fn reset_tag_relevance(&self, tag: &str) -> Result<(), JsError> {
        self.tasks.reset_tag_relevance(tag).map_err(error)
    }

    /// Every known Tag with its Tag Color and Relevance, by Relevance.
    #[wasm_bindgen(js_name = allTags)]
    pub fn all_tags(&self) -> Vec<TagEntry> {
        self.tasks
            .tags()
            .list()
            .into_iter()
            .map(Into::into)
            .collect()
    }

    /// Gives a Tag its Tag Color (`#rrggbb`), or Default for none.
    #[wasm_bindgen(js_name = setTagColor)]
    pub fn set_tag_color(&self, tag: &str, color: Option<String>) -> Result<(), JsError> {
        self.tasks
            .set_tag_color(tag, color.as_deref())
            .map_err(error)
    }

    /// Deletes a Tag: Removes it from every Task, Open or Closed, and every
    /// Filter's Group by, then forgets it and its Tag Color. An interrupted
    /// Delete can simply be repeated.
    #[wasm_bindgen(js_name = deleteTag)]
    pub fn delete_tag(&self, tag: &str) -> Result<(), JsError> {
        self.tasks.delete_tag(tag).map_err(error)
    }

    /// Every Open Task, Subtasks included, in the order of All Tasks.
    pub fn tasks(&self) -> Result<Vec<ListedTask>, JsError> {
        Ok(self.listed(self.tasks.rows().map_err(error)?))
    }

    /// The Open Task `id` as the lists show it; none if it is Closed or gone.
    pub fn task(&self, id: &str) -> Result<Option<ListedTask>, JsError> {
        let row = self.tasks.row(id).map_err(error)?;
        Ok(self.listed(row.into_iter().collect()).pop())
    }

    /// Creates a Filter at the end of the Filters list, refusing an empty
    /// Title, a Query that can't be read or a Group by that isn't a list of
    /// existing Tags (`@work @private`).
    #[wasm_bindgen(js_name = createFilter)]
    pub fn create_filter(
        &self,
        title: &str,
        query: &str,
        group_by: &str,
        now_seconds: f64,
        offset_minutes: i16,
    ) -> Result<Filter, JsError> {
        self.tasks
            .create_filter(title, query, group_by, now(now_seconds, offset_minutes))
            .map(Into::into)
            .map_err(error)
    }

    /// Changes a Filter's Title, Query and Group by, refusing what
    /// `createFilter` does.
    #[wasm_bindgen(js_name = editFilter)]
    pub fn edit_filter(
        &self,
        id: &str,
        title: &str,
        query: &str,
        group_by: &str,
        now_seconds: f64,
        offset_minutes: i16,
    ) -> Result<Filter, JsError> {
        self.tasks
            .edit_filter(id, title, query, group_by, now(now_seconds, offset_minutes))
            .map(Into::into)
            .map_err(error)
    }

    /// Moves a Filter before another, or to the end of the Filters list.
    #[wasm_bindgen(js_name = moveFilter)]
    pub fn move_filter(&self, id: &str, before: Option<String>) -> Result<(), JsError> {
        self.tasks.move_filter(id, before.as_deref()).map_err(error)
    }

    /// Deletes a Filter; no Task changes.
    #[wasm_bindgen(js_name = deleteFilter)]
    pub fn delete_filter(&self, id: &str) -> Result<(), JsError> {
        self.tasks.delete_filter(id).map_err(error)
    }

    /// Every Filter with its match count, in the Filters list's order.
    pub fn filters(&self, now_seconds: f64, offset_minutes: i16) -> Result<Vec<Filter>, JsError> {
        let found = (self.tasks)
            .filters(now(now_seconds, offset_minutes))
            .map_err(error)?;
        Ok(found.into_iter().map(Into::into).collect())
    }

    /// A Filter's Groups in display order, each with the Open Tasks it shows.
    #[wasm_bindgen(js_name = filterGroups)]
    pub fn filter_groups(
        &self,
        id: &str,
        now_seconds: f64,
        offset_minutes: i16,
    ) -> Result<Vec<ListedGroup>, JsError> {
        let groups = (self.tasks)
            .filter_groups(id, now(now_seconds, offset_minutes))
            .map_err(error)?;
        Ok(groups
            .into_iter()
            .map(|g| ListedGroup {
                tag: g.tag,
                tasks: self.listed(g.rows),
            })
            .collect())
    }

    /// Moves a Task before another in a Group of a Filter (none: among the Tasks
    /// without a Group), or to its end. Only that Group's order changes.
    #[wasm_bindgen(js_name = moveInFilter)]
    pub fn move_in_filter(
        &self,
        id: &str,
        group: Option<String>,
        task: &str,
        before: Option<String>,
        now_seconds: f64,
        offset_minutes: i16,
    ) -> Result<(), JsError> {
        self.tasks
            .move_in_filter(
                id,
                group.as_deref(),
                task,
                before.as_deref(),
                now(now_seconds, offset_minutes),
            )
            .map_err(error)
    }

    /// Makes a Task a Subtask of another it was dropped onto in a Group of a
    /// Filter; in Manual order it moves just below its new Parent's Subtasks.
    #[wasm_bindgen(js_name = makeSubtaskInFilter)]
    pub fn make_subtask_in_filter(
        &self,
        id: &str,
        group: Option<String>,
        task: &str,
        parent: &str,
        now_seconds: f64,
        offset_minutes: i16,
    ) -> Result<(), JsError> {
        self.tasks
            .make_subtask_in_filter(
                id,
                group.as_deref(),
                task,
                parent,
                now(now_seconds, offset_minutes),
            )
            .map_err(error)
    }

    /// Sorts a Filter by `key`; Manual keeps the order shown, a Sort key from
    /// Manual discards it. A key with a Direction takes `direction`, or its
    /// default (Ascending) if none. No Task changes.
    #[wasm_bindgen(js_name = setSort)]
    pub fn set_sort(
        &self,
        id: &str,
        key: FilterSortKey,
        direction: Option<Direction>,
        now_seconds: f64,
        offset_minutes: i16,
    ) -> Result<(), JsError> {
        let sort = match (key, direction) {
            (FilterSortKey::Priority, Some(direction)) => FilterSort::Priority(direction.into()),
            (FilterSortKey::Due, Some(direction)) => FilterSort::Due(direction.into()),
            (key, _) => FilterSort::Manual.with_key(key.into()),
        };
        (self.tasks)
            .set_sort(id, sort, now(now_seconds, offset_minutes))
            .map_err(error)
    }

    /// Checks a Query text without saving: what is wrong with it, or which of
    /// its Tags don't exist.
    #[wasm_bindgen(js_name = checkQuery)]
    pub fn check_query(&self, text: &str) -> QueryCheck {
        match self.tasks.check_query(text) {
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
    #[wasm_bindgen(js_name = checkGroupBy)]
    pub fn check_group_by(&self, text: &str) -> Option<String> {
        self.tasks.check_group_by(text).err().map(|e| e.to_string())
    }

    /// The known Tags to suggest for the Tag being typed at the end of a Query;
    /// none if it doesn't end in one. Picking one gives `completeTag`.
    #[wasm_bindgen(js_name = suggestQueryTags)]
    pub fn suggest_query_tags(&self, text: &str) -> Result<Vec<String>, JsError> {
        self.tasks.suggest_query_tags(text).map_err(error)
    }

    /// `suggestQueryTags` for a Group-by text, without the Tags it lists
    /// already.
    #[wasm_bindgen(js_name = suggestGroupByTags)]
    pub fn suggest_group_by_tags(&self, text: &str) -> Result<Vec<String>, JsError> {
        self.tasks.suggest_group_by_tags(text).map_err(error)
    }

    /// The direct Subtasks of an Open Task, in either list: Open or pending
    /// Done, in their manual order.
    pub fn subtasks(&self, parent: &str) -> Result<Vec<ListedTask>, JsError> {
        Ok(self.listed(self.tasks.subtasks(parent).map_err(error)?))
    }
}

/// `text` without the characters a Tag can never contain.
#[wasm_bindgen(js_name = stripForbiddenTagCharacters)]
pub fn strip_forbidden_tag_characters(text: &str) -> String {
    penta_base::tag::strip_forbidden(text)
}

/// Whether `tag` is a complete, valid Tag.
#[wasm_bindgen(js_name = isValidTag)]
pub fn is_valid_tag(tag: &str) -> bool {
    penta_base::tag::is_valid(tag)
}

/// `text` as a Query may be typed: lowercase, without what neither a Tag nor
/// the Query syntax can hold.
#[wasm_bindgen(js_name = typedQuery)]
pub fn typed_query(text: &str) -> String {
    penta_tasks::typed_query(text)
}

/// The Query or Group-by `text` with the Tag being typed at its end completed
/// to `tag`.
#[wasm_bindgen(js_name = completeTag)]
pub fn complete_tag(text: &str, tag: &str) -> String {
    penta_tasks::complete_tag(text, tag)
}
