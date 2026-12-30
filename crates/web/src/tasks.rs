//! The Tasks surface of the web exports (`interface/tasks.bind`), mirroring
//! `crates/bindings/src/tasks.rs`.
//!
//! The browser's storage is asynchronous, so the store works on files in
//! memory: the client hands in the files it has saved when opening, and after
//! each change saves the files `take_changes` names.

use crate::bookmarks::BookmarkStore;
use crate::notes::NoteStore;
use crate::owned;
use penta_tasks::{
    DayName, Direction, Due, Files, FilterSort, FilterSortKey, MemoryFiles, NewTask, QuickAdd, Row,
    ShortcutMeaning, TagQuery, Tasks, Urgency,
};
use std::fmt::Display;
use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

/// Why the Tasks couldn't be read or a change refused: the message of the failure.
#[derive(Debug)]
pub struct TasksError(String);

impl Display for TasksError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// `e` as the error JavaScript gets.
fn failed(e: impl Display) -> TasksError {
    TasksError(e.to_string())
}

/// How a Due date reads in a row, for the client to word; see
/// `penta_tasks::DueLabel`.
pub struct DueLabel {
    pub name: DayName,
    pub day: i32,
    pub time: Option<String>,
    pub urgency: Urgency,
}

/// How `due` (as `ListedTask.due` has it) reads in a row at the instant
/// `seconds` in a zone `offset_minutes` east of UTC, which is
/// `due_offset_minutes` on the Due date; none if `due` is no Due date.
pub fn due_label(
    due: &str,
    seconds: f64,
    offset_minutes: i16,
    due_offset_minutes: i16,
) -> Option<DueLabel> {
    let label = Due::parse(due)?.label(now(seconds, offset_minutes), due_offset_minutes);
    Some(DueLabel {
        name: label.name,
        day: label.day.epoch_days() as i32,
        time: label.time,
        urgency: label.urgency,
    })
}

/// Every Sort key, in the order a menu lists them.
pub fn sort_keys() -> Vec<FilterSortKey> {
    FilterSortKey::ALL.into()
}

/// The client's instant, in seconds, and zone, in minutes east of UTC, which a
/// Filter's dates are judged by.
fn now(seconds: f64, offset_minutes: i16) -> penta_tasks::Now {
    penta_tasks::Now {
        // Whole seconds; the cast saturates.
        unix_seconds: seconds.floor() as i64,
        offset_minutes,
    }
}

/// A Filter: a Title and a Query, see `penta_tasks::Filter`; its Sort laid flat.
pub struct Filter {
    pub id: String,
    pub title: String,
    pub query: String,
    pub sort_key: FilterSortKey,
    pub sort_direction: Option<Direction>,
    pub group_by: String,
    pub matches: u32,
    pub error: Option<String>,
}

impl From<penta_tasks::Filter> for Filter {
    fn from(f: penta_tasks::Filter) -> Self {
        Self {
            id: f.id,
            title: f.title,
            query: f.query,
            sort_key: f.sort.key(),
            sort_direction: match f.sort {
                FilterSort::Manual => None,
                FilterSort::Priority(direction) | FilterSort::Due(direction) => Some(direction),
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

/// What is wrong with a Query text, and where.
pub struct QueryProblem {
    pub position: u32,
    pub message: String,
}

/// What checking a Query text found.
pub struct QueryCheck {
    pub problem: Option<QueryProblem>,
    pub unknown: Vec<String>,
}

/// A Tag that exists, with its Tag Color and Relevance.
pub struct TagEntry {
    pub name: String,
    pub color: Option<String>,
    /// A JavaScript number, not a `BigInt`.
    pub relevance: f64,
}

impl From<penta_base::tags::Entry> for TagEntry {
    fn from(e: penta_base::tags::Entry) -> Self {
        Self {
            name: e.name,
            color: e.color,
            relevance: e.relevance as f64,
        }
    }
}

/// A Shortcut in a Quick Add text, at `start..end` in UTF-16 code units. It
/// sets a Priority, adds a Tag, or sets a day or a time of day; one of them.
pub struct QuickShortcut {
    pub start: u32,
    pub end: u32,
    pub priority: Option<u8>,
    pub tag: Option<String>,
    pub day: Option<String>,
    pub time: Option<String>,
}

impl From<penta_tasks::QuickShortcut> for QuickShortcut {
    fn from(s: penta_tasks::QuickShortcut) -> Self {
        let mut shortcut = Self {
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
    }
}

/// The text of a Title field with Shortcuts in it, see `penta_tasks::QuickAdd`.
/// One per field; the object is shared, so it locks.
pub struct TaskQuickAdd(Mutex<QuickAdd>);

impl TaskQuickAdd {
    pub fn new() -> Self {
        Self(Mutex::new(QuickAdd::new()))
    }

    pub fn from_title(title: &str) -> Self {
        Self(Mutex::new(QuickAdd::from_title(title)))
    }

    pub fn replace(&self, start: u32, end: u32, with: &str) {
        self.lock().replace(start, end, with);
    }

    pub fn ignore(&self, at: u32) {
        self.lock().ignore(at);
    }

    pub fn ignore_priority(&self) {
        self.lock().ignore_priority();
    }

    pub fn move_cursor(&self, at: u32) {
        self.lock().move_cursor(at);
    }

    pub fn cursor(&self) -> u32 {
        self.lock().cursor()
    }

    pub fn text(&self) -> String {
        self.lock().text()
    }

    pub fn highlights(&self, seconds: f64, offset_minutes: i16) -> Vec<QuickShortcut> {
        let found = self.lock().highlights(now(seconds, offset_minutes));
        found.into_iter().map(Into::into).collect()
    }

    pub fn title(&self) -> String {
        self.lock().title()
    }

    pub fn priority(&self) -> Option<u8> {
        self.lock().priority()
    }

    pub fn due(&self, seconds: f64, offset_minutes: i16) -> Option<String> {
        let due = self.lock().due(now(seconds, offset_minutes));
        due.map(|due| due.to_string())
    }

    pub fn tags(&self) -> Vec<String> {
        self.lock().tags()
    }

    pub fn tags_with(&self, picked: Vec<&str>) -> Vec<String> {
        self.lock().tags_with(owned(picked))
    }

    pub fn tag_query(&self) -> Option<TagQuery> {
        self.lock().tag_query()
    }

    pub fn pick_tag(&self, tag: &str) {
        self.lock().pick_tag(tag);
    }

    /// A copy of the field as it is now, for the Command Menu.
    pub(crate) fn quick_add(&self) -> QuickAdd {
        self.lock().clone()
    }

    fn lock(&self) -> MutexGuard<'_, QuickAdd> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Default for TaskQuickAdd {
    fn default() -> Self {
        Self::new()
    }
}

/// The Tasks a Filter shows under one heading.
pub struct ListedGroup {
    pub tag: Option<String>,
    pub tasks: Vec<ListedTask>,
}

/// A Task as the lists show it, one row of a flat list.
pub struct ListedTask {
    pub id: String,
    pub title: String,
    pub priority: u8,
    /// As `2025-06-03` or `2025-06-03T14:00+02:00`.
    pub due: Option<String>,
    pub description: String,
    pub tags: Vec<TagEntry>,
    pub parent: Option<String>,
    pub parent_title: Option<String>,
    pub open_subtasks: u32,
    pub blocked: bool,
    pub blocked_by: Vec<penta_tasks::Blocker>,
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
/// unchanged `new`.
pub fn rename_tag(
    tasks: Arc<TaskStore>,
    notes: Arc<NoteStore>,
    bookmarks: Arc<BookmarkStore>,
    old: &str,
    new: &str,
) -> Result<(), TasksError> {
    tasks.tasks.rename_tag(old, new).map_err(failed)?;
    notes
        .notes
        .rename_tag_everywhere(old, new)
        .map_err(failed)?;
    (bookmarks.bookmarks.rename_tag_everywhere(old, new)).map_err(failed)
}

/// The folder `Tasks` is kept in, in the app's storage.
pub fn folder() -> String {
    Tasks::FOLDER.to_owned()
}

/// The files to load, by their paths in the app's storage, `*` standing for any name.
pub fn text_files() -> Vec<String> {
    Tasks::text_files()
}

/// The Tasks of this Device, see `penta_tasks::Tasks`. What the interface file says about it; each
/// method is the core's, with the error as the bindings tell it.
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
        tags: Vec<&str>,
        due_date: Option<&str>,
        description: Option<&str>,
    ) -> Result<String, TasksError> {
        let new = NewTask {
            description: description.unwrap_or_default().to_owned(),
            priority,
            tags: owned(tags),
            due: due(due_date)?,
            parent,
            ..NewTask::titled(title)
        };
        self.tasks.create(new).map(|task| task.id).map_err(failed)
    }

    pub fn new() -> Self {
        let files = Arc::new(MemoryFiles::default());
        let tasks = Tasks::open_in(files.clone(), Tasks::FOLDER);
        Self { files, tasks }
    }

    pub fn load_file(&self, path: &str, text: &str) {
        self.files.load(Path::new(path), text.to_owned());
    }

    pub fn take_changes(&self) -> Vec<String> {
        let changes = self.files.take_changes();
        changes
            .into_iter()
            .map(|p| p.to_string_lossy().into_owned())
            .collect()
    }

    pub fn file(&self, path: &str) -> Option<String> {
        self.files.read(Path::new(path)).ok()
    }

    pub fn file_bytes(&self, path: &str) -> Option<Vec<u8>> {
        self.files.read_bytes(Path::new(path)).ok()
    }

    pub fn add_attachment(&self, bytes: &[u8]) -> Result<String, TasksError> {
        self.tasks.add_attachment(bytes).map_err(failed)
    }

    pub fn release_attachments(&self, references: Vec<&str>) -> Result<(), TasksError> {
        (self.tasks.release_attachments(&owned(references))).map_err(failed)
    }

    pub fn unload_file(&self, path: &str) {
        self.files.unload(Path::new(path));
    }

    pub fn create(
        &self,
        title: &str,
        priority: u8,
        tags: Vec<&str>,
        due_date: Option<&str>,
        description: Option<&str>,
    ) -> Result<String, TasksError> {
        self.create_under(None, title, priority, tags, due_date, description)
    }

    pub fn create_subtask(
        &self,
        parent: &str,
        title: &str,
        priority: u8,
        tags: Vec<&str>,
        due_date: Option<&str>,
        description: Option<&str>,
    ) -> Result<String, TasksError> {
        let parent = Some(parent.to_owned());
        self.create_under(parent, title, priority, tags, due_date, description)
    }

    pub fn new_quick_add(&self, filter: Option<&str>) -> Result<Arc<TaskQuickAdd>, TasksError> {
        let quick_add = self.tasks.new_quick_add(filter).map_err(failed)?;
        Ok(Arc::new(TaskQuickAdd(Mutex::new(quick_add))))
    }

    pub fn filter_showing(
        &self,
        task: &str,
        preferred: Option<&str>,
        now_seconds: f64,
        offset_minutes: i16,
    ) -> Result<Option<String>, TasksError> {
        let now = now(now_seconds, offset_minutes);
        (self.tasks.filter_showing(task, preferred, now)).map_err(failed)
    }

    pub fn move_subtask(&self, id: &str, before: Option<&str>) -> Result<(), TasksError> {
        self.tasks
            .move_subtask(id, before)
            .map(drop)
            .map_err(failed)
    }

    pub fn close(&self, id: &str) -> Result<(), TasksError> {
        self.tasks.close(id).map_err(failed)
    }

    pub fn revert(&self) {
        self.tasks.revert();
    }

    pub fn commit(&self) -> Result<(), TasksError> {
        self.tasks.commit().map_err(failed)
    }

    pub fn set_blocked_by(&self, id: &str, blockers: Vec<&str>) -> Result<(), TasksError> {
        self.tasks
            .set_blocked_by(id, &owned(blockers))
            .map(drop)
            .map_err(failed)
    }

    pub fn blocker_candidates(&self, id: &str) -> Result<Vec<ListedTask>, TasksError> {
        Ok(self.listed(self.tasks.blocker_candidates(id).map_err(failed)?))
    }

    pub fn edit(
        &self,
        id: &str,
        title: &str,
        description: &str,
        priority: u8,
        tags: Vec<&str>,
        due_date: Option<&str>,
    ) -> Result<(), TasksError> {
        self.tasks
            .edit(
                id,
                title,
                description,
                priority,
                &owned(tags),
                due(due_date)?,
            )
            .map(drop)
            .map_err(failed)
    }

    pub fn add_tag(&self, id: &str, tag: &str) -> Result<(), TasksError> {
        self.tasks.add_tag(id, tag).map(drop).map_err(failed)
    }

    pub fn toggle_tag(&self, id: &str, tag: &str) -> Result<(), TasksError> {
        self.tasks.toggle_tag(id, tag).map(drop).map_err(failed)
    }

    pub fn set_priority(&self, id: &str, priority: u8) -> Result<(), TasksError> {
        self.tasks
            .set_priority(id, priority)
            .map(drop)
            .map_err(failed)
    }

    pub fn suggest_tags(
        &self,
        query: &str,
        leave_out: Vec<&str>,
    ) -> Result<penta_base::tags::Suggestions, TasksError> {
        (self.tasks.suggest_tags(query, &owned(leave_out))).map_err(failed)
    }

    pub fn reset_tag_relevance(&self, tag: &str) -> Result<(), TasksError> {
        self.tasks.reset_tag_relevance(tag).map_err(failed)
    }

    pub fn all_tags(&self) -> Vec<TagEntry> {
        let tags = self.tasks.tags().list();
        tags.into_iter().map(Into::into).collect()
    }

    pub fn set_tag_color(&self, tag: &str, color: Option<&str>) -> Result<(), TasksError> {
        self.tasks.set_tag_color(tag, color).map_err(failed)
    }

    pub fn delete_tag(&self, tag: &str) -> Result<(), TasksError> {
        self.tasks.delete_tag(tag).map_err(failed)
    }

    pub fn tasks(&self) -> Result<Vec<ListedTask>, TasksError> {
        Ok(self.listed(self.tasks.rows().map_err(failed)?))
    }

    pub fn task(&self, id: &str) -> Result<Option<ListedTask>, TasksError> {
        let row = self.tasks.row(id).map_err(failed)?;
        Ok(self.listed(row.into_iter().collect()).pop())
    }

    pub fn create_filter(
        &self,
        title: &str,
        query: &str,
        group_by: &str,
        now_seconds: f64,
        offset_minutes: i16,
    ) -> Result<Filter, TasksError> {
        self.tasks
            .create_filter(title, query, group_by, now(now_seconds, offset_minutes))
            .map(Into::into)
            .map_err(failed)
    }

    pub fn edit_filter(
        &self,
        id: &str,
        title: &str,
        query: &str,
        group_by: &str,
        now_seconds: f64,
        offset_minutes: i16,
    ) -> Result<Filter, TasksError> {
        self.tasks
            .edit_filter(id, title, query, group_by, now(now_seconds, offset_minutes))
            .map(Into::into)
            .map_err(failed)
    }

    pub fn move_filter(&self, id: &str, before: Option<&str>) -> Result<(), TasksError> {
        self.tasks.move_filter(id, before).map_err(failed)
    }

    pub fn delete_filter(&self, id: &str) -> Result<(), TasksError> {
        self.tasks.delete_filter(id).map_err(failed)
    }

    pub fn filters(
        &self,
        now_seconds: f64,
        offset_minutes: i16,
    ) -> Result<Vec<Filter>, TasksError> {
        let found = (self.tasks)
            .filters(now(now_seconds, offset_minutes))
            .map_err(failed)?;
        Ok(found.into_iter().map(Into::into).collect())
    }

    pub fn filter_groups(
        &self,
        id: &str,
        now_seconds: f64,
        offset_minutes: i16,
    ) -> Result<Vec<ListedGroup>, TasksError> {
        let groups = (self.tasks)
            .filter_groups(id, now(now_seconds, offset_minutes))
            .map_err(failed)?;
        Ok(groups
            .into_iter()
            .map(|g| ListedGroup {
                tag: g.tag,
                tasks: self.listed(g.rows),
            })
            .collect())
    }

    pub fn move_in_filter(
        &self,
        id: &str,
        group: Option<&str>,
        task: &str,
        before: Option<&str>,
        now_seconds: f64,
        offset_minutes: i16,
    ) -> Result<(), TasksError> {
        let now = now(now_seconds, offset_minutes);
        (self.tasks.move_in_filter(id, group, task, before, now)).map_err(failed)
    }

    pub fn make_subtask_in_filter(
        &self,
        id: &str,
        group: Option<&str>,
        task: &str,
        parent: &str,
        now_seconds: f64,
        offset_minutes: i16,
    ) -> Result<(), TasksError> {
        let now = now(now_seconds, offset_minutes);
        (self
            .tasks
            .make_subtask_in_filter(id, group, task, parent, now))
        .map_err(failed)
    }

    pub fn set_sort(
        &self,
        id: &str,
        key: FilterSortKey,
        direction: Option<Direction>,
        now_seconds: f64,
        offset_minutes: i16,
    ) -> Result<(), TasksError> {
        let sort = match (key, direction) {
            (FilterSortKey::Priority, Some(direction)) => FilterSort::Priority(direction),
            (FilterSortKey::Due, Some(direction)) => FilterSort::Due(direction),
            (key, _) => FilterSort::Manual.with_key(key),
        };
        (self.tasks)
            .set_sort(id, sort, now(now_seconds, offset_minutes))
            .map_err(failed)
    }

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

    pub fn check_group_by(&self, text: &str) -> Option<String> {
        self.tasks.check_group_by(text).err().map(|e| e.to_string())
    }

    pub fn suggest_query_tags(&self, text: &str) -> Result<Vec<String>, TasksError> {
        self.tasks.suggest_query_tags(text).map_err(failed)
    }

    pub fn suggest_group_by_tags(&self, text: &str) -> Result<Vec<String>, TasksError> {
        self.tasks.suggest_group_by_tags(text).map_err(failed)
    }

    pub fn subtasks(&self, parent: &str) -> Result<Vec<ListedTask>, TasksError> {
        Ok(self.listed(self.tasks.subtasks(parent).map_err(failed)?))
    }
}

/// The Due date `text` holds, in the form `ListedTask.due` has; none for none.
fn due(text: Option<&str>) -> Result<Option<Due>, TasksError> {
    text.map(|t| Due::parse(t).ok_or_else(|| failed(penta_tasks::Error::InvalidDue)))
        .transpose()
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: (f64, i16) = (1_750_000_000.0, 0);

    #[test]
    fn a_listed_task_carries_each_tags_color_and_its_blockers() {
        let store = TaskStore::new();
        let blocker = store.create("Blocker", 4, vec![], None, None).unwrap();
        let id = store
            .create("Task", 2, vec!["work"], Some("2025-06-03"), Some("text"))
            .unwrap();
        store.set_tag_color("work", Some("#d0021b")).unwrap();
        store.set_blocked_by(&id, vec![&blocker]).unwrap();

        let task = store.task(&id).unwrap().unwrap();
        assert_eq!(task.due.as_deref(), Some("2025-06-03"));
        assert_eq!(task.tags[0].name, "work");
        assert_eq!(task.tags[0].color.as_deref(), Some("#d0021b"));
        assert!(task.blocked);
        assert_eq!(task.blocked_by[0].title, "Blocker");
        assert!(store.create("x", 4, vec![], Some("nope"), None).is_err());
    }

    #[test]
    fn a_filter_lays_its_sort_flat_and_its_groups_list_their_tasks() {
        let store = TaskStore::new();
        store.create("t", 1, vec!["work"], None, None).unwrap();
        let (now, offset) = NOW;
        let filter = store
            .create_filter("All", "*", "@work", now, offset)
            .unwrap();
        assert_eq!(filter.group_by, "@work");
        assert!(filter.sort_direction.is_none());
        store
            .set_sort(&filter.id, FilterSortKey::Due, None, now, offset)
            .unwrap();
        let found = store.filters(now, offset).unwrap();
        assert!(matches!(found[0].sort_key, FilterSortKey::Due));
        assert!(matches!(
            found[0].sort_direction,
            Some(Direction::Ascending)
        ));
        let groups = store.filter_groups(&filter.id, now, offset).unwrap();
        let headed: Vec<_> = groups
            .iter()
            .map(|g| (g.tag.as_deref(), g.tasks.len()))
            .collect();
        assert_eq!(headed, [(None, 0), (Some("work"), 1)]);
    }

    #[test]
    fn quick_add_flattens_each_shortcut_to_what_it_sets() {
        let field = TaskQuickAdd::from_title("");
        field.replace(0, 0, "Buy milk p1 @home");
        let (now, offset) = NOW;
        let found = field.highlights(now, offset);
        let meanings: Vec<_> = found
            .iter()
            .map(|s| (s.priority, s.tag.as_deref()))
            .collect();
        assert_eq!(meanings, [(Some(1), None), (None, Some("home"))]);
        assert_eq!(field.title(), "Buy milk");
    }

    #[test]
    fn renaming_a_tag_reaches_the_tasks_notes_and_bookmarks() {
        let tasks = Arc::new(TaskStore::new());
        let notes = Arc::new(NoteStore::new());
        let bookmarks = Arc::new(BookmarkStore::new());
        let task = tasks.create("t", 4, vec!["wrok"], None, None).unwrap();
        let note = notes.create(vec!["wrok"]).unwrap();

        let rename =
            |old, new| rename_tag(tasks.clone(), notes.clone(), bookmarks.clone(), old, new);
        rename("wrok", "work").unwrap();

        assert_eq!(tasks.task(&task).unwrap().unwrap().tags[0].name, "work");
        assert_eq!(notes.read(&note.id).unwrap().tags, ["work"]);
        assert!(rename("work", "Bad").is_err());
    }
}
