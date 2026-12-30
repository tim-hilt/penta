//! The Tasks surface (`interface/tasks.bind`, ADR-0049): the Tasks store and the Quick Add field.
//! The logic lives in `penta-tasks`; this holds what the interface adds: the rows the lists
//! show, with their Tags in their Tag Colors, and the errors as the bindings tell them.

use std::path::Path;
use std::sync::{Arc, Mutex};

use crate::bookmarks::BookmarkStore;
use crate::notes::NoteStore;
use penta_base::tags::{Entry as TagEntry, Suggestions as TagSuggestions, Tags};
use penta_tasks::{
    Blocker, Due, DueLabel, DueNotification, Error, Filter, FilterSort, FilterSortKey, NewTask,
    Now, QuickAdd, QuickShortcut, Row, TagQuery, Task, Tasks,
};

/// Why a Task wasn't saved or the Tasks couldn't be read.
#[derive(Debug)]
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
    InvalidQuery { message: String },
    InvalidGroupBy { message: String },
    Failed { message: String },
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
            Self::InvalidQuery { message }
            | Self::InvalidGroupBy { message }
            | Self::Failed { message } => f.write_str(message),
        }
    }
}

impl From<std::io::Error> for TasksError {
    fn from(e: std::io::Error) -> Self {
        Self::Failed {
            message: e.to_string(),
        }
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
            Error::InvalidQuery(e) => Self::InvalidQuery {
                message: e.to_string(),
            },
            e @ (Error::UnknownGroupByTag(_) | Error::InvalidGroupByTag(_)) => {
                Self::InvalidGroupBy {
                    message: e.to_string(),
                }
            }
            // Only the CLI replaces a Task by Markdown.
            e @ (Error::NotATask | Error::IdChanged) => Self::Failed {
                message: e.to_string(),
            },
            Error::Io(e) => e.into(),
        }
    }
}

/// How `due` reads in a row at `now`; see `penta_tasks::Due::label`.
pub fn due_label(due: Due, now: Now, offset_minutes: i16) -> DueLabel {
    due.label(now, offset_minutes)
}

/// Every Sort key, in the order a menu lists them.
pub fn sort_keys() -> Vec<FilterSortKey> {
    FilterSortKey::ALL.to_vec()
}

/// The key of a Sort.
pub fn sort_key(sort: FilterSort) -> FilterSortKey {
    sort.key()
}

/// `sort` with another key.
pub fn sort_with_key(sort: FilterSort, key: FilterSortKey) -> FilterSort {
    sort.with_key(key)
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

/// The Tasks a Filter shows under one heading, see `penta_tasks::Group`.
pub struct ListedGroup {
    pub tag: Option<String>,
    pub tasks: Vec<ListedTask>,
}

/// A Task as the lists show it, one row of a flat list, see `penta_tasks::Task`.
pub struct ListedTask {
    pub id: String,
    pub title: String,
    pub priority: u8,
    pub due: Option<Due>,
    pub description: String,
    pub tags: Vec<TagEntry>,
    pub parent: Option<String>,
    pub parent_title: Option<String>,
    pub open_subtasks: u32,
    pub blocked: bool,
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

/// `strings` as the core takes them.
fn owned(strings: Vec<&str>) -> Vec<String> {
    strings.into_iter().map(str::to_owned).collect()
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

    pub fn snapshot(&self) -> Arc<Self> {
        Arc::new(Self(Mutex::new(self.quick_add())))
    }

    pub fn text(&self) -> String {
        self.lock().text()
    }

    pub fn highlights(&self, now: Now) -> Vec<QuickShortcut> {
        self.lock().highlights(now)
    }

    pub fn title(&self) -> String {
        self.lock().title()
    }

    pub fn priority(&self) -> Option<u8> {
        self.lock().priority()
    }

    pub fn due(&self, now: Now) -> Option<Due> {
        self.lock().due(now)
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

impl Default for TaskQuickAdd {
    fn default() -> Self {
        Self::new()
    }
}

/// Renames a Tag on every Task, Note and Bookmark; see `Tasks::rename_tag`.
/// `InvalidTag`, changing nothing, for an unknown `old` or an invalid or
/// unchanged `new`.
pub fn rename_tag(
    tasks: Arc<TaskStore>,
    notes: Arc<NoteStore>,
    bookmarks: Arc<BookmarkStore>,
    old: &str,
    new: &str,
) -> Result<(), TasksError> {
    tasks.0.rename_tag(old, new).map_err(|e| match e.kind() {
        std::io::ErrorKind::InvalidInput => TasksError::InvalidTag,
        _ => e.into(),
    })?;
    notes.0.rename_tag_everywhere(old, new)?;
    bookmarks.0.rename_tag_everywhere(old, new)?;
    Ok(())
}

/// The Tasks in a folder. What the interface file says about it; each method is the core's,
/// with the rows as the lists show them and the error as the bindings tell it.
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

    pub fn open(root: &str) -> Result<Self, TasksError> {
        Ok(Self(Tasks::open(root)?))
    }

    pub fn add_attachment(&self, bytes: &[u8]) -> Result<String, TasksError> {
        Ok(self.0.add_attachment(bytes)?)
    }

    pub fn add_attachment_file(&self, path: &str) -> Result<String, TasksError> {
        Ok(self.0.add_attachment_file(Path::new(path))?)
    }

    pub fn attachment_file(&self, reference: &str) -> Option<String> {
        let path = self.0.attachment_file(reference)?;
        Some(path.to_string_lossy().into_owned())
    }

    pub fn read_attachment(&self, reference: &str) -> Result<Vec<u8>, TasksError> {
        Ok(self.0.read_attachment(reference)?)
    }

    pub fn release_attachments(&self, references: Vec<&str>) -> Result<(), TasksError> {
        Ok(self.0.release_attachments(&owned(references))?)
    }

    pub fn move_subtask(&self, id: &str, before: Option<&str>) -> Result<ListedTask, TasksError> {
        Ok(self.listed(self.0.move_subtask(id, before)?))
    }

    pub fn close(&self, id: &str) -> Result<(), TasksError> {
        Ok(self.0.close(id)?)
    }

    pub fn revert(&self) {
        self.0.revert();
    }

    pub fn commit(&self) -> Result<(), TasksError> {
        Ok(self.0.commit()?)
    }

    pub fn create(
        &self,
        title: &str,
        priority: u8,
        tags: Vec<&str>,
        due: Option<Due>,
        description: &str,
    ) -> Result<ListedTask, TasksError> {
        Ok(self.listed(self.0.create(NewTask {
            priority,
            tags: owned(tags),
            due,
            description: description.to_owned(),
            ..NewTask::titled(title.to_owned())
        })?))
    }

    pub fn create_subtask(
        &self,
        parent: &str,
        title: &str,
        priority: u8,
        tags: Vec<&str>,
        due: Option<Due>,
        description: &str,
    ) -> Result<ListedTask, TasksError> {
        Ok(self.listed(self.0.create(NewTask {
            priority,
            tags: owned(tags),
            due,
            description: description.to_owned(),
            parent: Some(parent.to_owned()),
            ..NewTask::titled(title.to_owned())
        })?))
    }

    pub fn new_quick_add(&self, filter: Option<&str>) -> Result<Arc<TaskQuickAdd>, TasksError> {
        let quick_add = self.0.new_quick_add(filter)?;
        Ok(Arc::new(TaskQuickAdd(Mutex::new(quick_add))))
    }

    pub fn filter_showing(
        &self,
        task: &str,
        preferred: Option<&str>,
        now: Now,
    ) -> Result<Option<String>, TasksError> {
        Ok(self.0.filter_showing(task, preferred, now)?)
    }

    pub fn edit(
        &self,
        id: &str,
        title: &str,
        description: &str,
        priority: u8,
        tags: Vec<&str>,
        due: Option<Due>,
    ) -> Result<ListedTask, TasksError> {
        let tags = owned(tags);
        Ok(self.listed(self.0.edit(id, title, description, priority, &tags, due)?))
    }

    pub fn add_tag(&self, id: &str, tag: &str) -> Result<ListedTask, TasksError> {
        Ok(self.listed(self.0.add_tag(id, tag)?))
    }

    pub fn toggle_tag(&self, id: &str, tag: &str) -> Result<ListedTask, TasksError> {
        Ok(self.listed(self.0.toggle_tag(id, tag)?))
    }

    pub fn set_priority(&self, id: &str, priority: u8) -> Result<ListedTask, TasksError> {
        Ok(self.listed(self.0.set_priority(id, priority)?))
    }

    pub fn set_blocked_by(&self, id: &str, blockers: Vec<&str>) -> Result<ListedTask, TasksError> {
        Ok(self.listed(self.0.set_blocked_by(id, &owned(blockers))?))
    }

    pub fn blocker_candidates(&self, id: &str) -> Result<Vec<ListedTask>, TasksError> {
        Ok(self.listed_rows(self.0.blocker_candidates(id)?))
    }

    pub fn suggest_tags(
        &self,
        query: &str,
        leave_out: Vec<&str>,
    ) -> Result<TagSuggestions, TasksError> {
        Ok(self.0.suggest_tags(query, &owned(leave_out))?)
    }

    pub fn set_tag_color(&self, tag: &str, color: Option<&str>) -> Result<(), TasksError> {
        Ok(self.0.set_tag_color(tag, color)?)
    }

    pub fn delete_tag(&self, tag: &str) -> Result<(), TasksError> {
        Ok(self.0.delete_tag(tag)?)
    }

    pub fn reset_tag_relevance(&self, tag: &str) -> Result<(), TasksError> {
        Ok(self.0.reset_tag_relevance(tag)?)
    }

    pub fn tags(&self) -> Vec<TagEntry> {
        self.0.tags().list()
    }

    pub fn tasks(&self) -> Result<Vec<ListedTask>, TasksError> {
        Ok(self.listed_rows(self.0.rows()?))
    }

    pub fn task(&self, id: &str) -> Result<Option<ListedTask>, TasksError> {
        Ok(self
            .listed_rows(self.0.row(id)?.into_iter().collect())
            .pop())
    }

    pub fn notifications(&self, now: Now) -> Result<Vec<DueNotification>, TasksError> {
        Ok(self.0.notifications(now)?)
    }

    pub fn create_filter(
        &self,
        title: &str,
        query: &str,
        group_by: &str,
        now: Now,
    ) -> Result<Filter, TasksError> {
        Ok(self.0.create_filter(title, query, group_by, now)?)
    }

    pub fn edit_filter(
        &self,
        id: &str,
        title: &str,
        query: &str,
        group_by: &str,
        now: Now,
    ) -> Result<Filter, TasksError> {
        Ok(self.0.edit_filter(id, title, query, group_by, now)?)
    }

    pub fn move_filter(&self, id: &str, before: Option<&str>) -> Result<(), TasksError> {
        Ok(self.0.move_filter(id, before)?)
    }

    pub fn delete_filter(&self, id: &str) -> Result<(), TasksError> {
        Ok(self.0.delete_filter(id)?)
    }

    pub fn filters(&self, now: Now) -> Result<Vec<Filter>, TasksError> {
        Ok(self.0.filters(now)?)
    }

    pub fn filter_groups(&self, id: &str, now: Now) -> Result<Vec<ListedGroup>, TasksError> {
        Ok(self
            .0
            .filter_groups(id, now)?
            .into_iter()
            .map(|g| ListedGroup {
                tag: g.tag,
                tasks: self.listed_rows(g.rows),
            })
            .collect())
    }

    pub fn move_in_filter(
        &self,
        id: &str,
        group: Option<&str>,
        task: &str,
        before: Option<&str>,
        now: Now,
    ) -> Result<(), TasksError> {
        Ok(self.0.move_in_filter(id, group, task, before, now)?)
    }

    pub fn make_subtask_in_filter(
        &self,
        id: &str,
        group: Option<&str>,
        task: &str,
        parent: &str,
        now: Now,
    ) -> Result<(), TasksError> {
        Ok(self
            .0
            .make_subtask_in_filter(id, group, task, parent, now)?)
    }

    pub fn set_sort(&self, id: &str, sort: FilterSort, now: Now) -> Result<(), TasksError> {
        Ok(self.0.set_sort(id, sort, now)?)
    }

    pub fn check_query(&self, text: &str) -> QueryCheck {
        match self.0.check_query(text) {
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
        self.0.check_group_by(text).err().map(|e| e.to_string())
    }

    pub fn suggest_query_tags(&self, text: &str) -> Result<Vec<String>, TasksError> {
        Ok(self.0.suggest_query_tags(text)?)
    }

    pub fn suggest_group_by_tags(&self, text: &str) -> Result<Vec<String>, TasksError> {
        Ok(self.0.suggest_group_by_tags(text)?)
    }

    pub fn subtasks(&self, parent: &str) -> Result<Vec<ListedTask>, TasksError> {
        Ok(self.listed_rows(self.0.subtasks(parent)?))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: Now = Now {
        unix_seconds: 0,
        offset_minutes: 0,
    };

    /// Stores in a folder of their own, removed when it is dropped.
    struct Folder(std::path::PathBuf);

    impl Folder {
        fn new(name: &str) -> Self {
            let dir =
                std::env::temp_dir().join(format!("penta-bindings-{name}-{}", std::process::id()));
            Self(dir)
        }

        fn path(&self, name: &str) -> String {
            self.0.join(name).to_string_lossy().into_owned()
        }

        fn tasks(&self) -> TaskStore {
            TaskStore::open(&self.path("Tasks")).unwrap()
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            std::fs::remove_dir_all(&self.0).unwrap();
        }
    }

    fn colors(task: &ListedTask) -> Vec<(&str, Option<&str>)> {
        let tags = task.tags.iter();
        tags.map(|t| (t.name.as_str(), t.color.as_deref()))
            .collect()
    }

    fn create(store: &TaskStore, title: &str, tags: Vec<&str>) -> ListedTask {
        store.create(title, 4, tags, None, "").unwrap()
    }

    #[test]
    fn a_snapshot_of_the_field_does_not_follow_it() {
        let field = TaskQuickAdd::new();
        field.replace(0, 0, "buy p1");
        let snapshot = field.snapshot();
        field.replace(0, 6, "sell");
        assert_eq!(
            (snapshot.text().as_str(), snapshot.priority()),
            ("buy p1", Some(1))
        );
    }

    #[test]
    fn listed_tasks_carry_their_tags_in_their_tag_colors() {
        let folder = Folder::new("colors");
        let store = folder.tasks();
        let task = create(&store, "t", vec![]);
        store.add_tag(&task.id, "home").unwrap();
        let task = store.add_tag(&task.id, "work").unwrap();
        assert_eq!(colors(&task), [("home", None), ("work", None)]);

        store.set_tag_color("work", Some("#d0021b")).unwrap();
        let listed = store.tasks().unwrap();
        assert_eq!(
            colors(&listed[0]),
            [("home", None), ("work", Some("#d0021b"))]
        );

        store.set_tag_color("work", None).unwrap();
        assert_eq!(colors(&store.tasks().unwrap()[0])[1], ("work", None));
    }

    #[test]
    fn deleting_a_tag_removes_it_from_every_task_and_forgets_it() {
        let folder = Folder::new("delete");
        let store = folder.tasks();
        let task = create(&store, "t", vec![]);
        store.add_tag(&task.id, "home").unwrap();
        store.add_tag(&task.id, "work").unwrap();
        store.set_tag_color("work", Some("#d0021b")).unwrap();

        store.delete_tag("work").unwrap();

        let listed = store.tasks().unwrap();
        assert_eq!(colors(&listed[0]), [("home", None)]);
        let names: Vec<_> = store.tags().into_iter().map(|t| t.name).collect();
        assert_eq!(names, ["home"]);
    }

    /// The three stores a Tag is renamed in.
    fn stores(folder: &Folder) -> (Arc<TaskStore>, Arc<NoteStore>, Arc<BookmarkStore>) {
        (
            Arc::new(folder.tasks()),
            Arc::new(NoteStore::open(&folder.path("Notes")).unwrap()),
            Arc::new(BookmarkStore::open(&folder.path("Bookmarks")).unwrap()),
        )
    }

    #[test]
    fn one_rename_reaches_tasks_notes_and_bookmarks_keeping_the_tag_color_and_refuses_bad_input() {
        let folder = Folder::new("rename");
        let (store, notes, bookmarks) = stores(&folder);
        let task = create(&store, "t", vec!["home", "wrok"]);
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
        store.set_tag_color("wrok", Some("#d0021b")).unwrap();

        let rename =
            |old, new| rename_tag(store.clone(), notes.clone(), bookmarks.clone(), old, new);
        rename("wrok", "work").unwrap();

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
            assert!(
                matches!(rename(old, new), Err(TasksError::InvalidTag)),
                "{old} {new}"
            );
        }
    }

    #[test]
    fn one_rename_onto_a_known_tag_merges_it_in_every_context() {
        let folder = Folder::new("merge");
        let (store, notes, bookmarks) = stores(&folder);
        create(&store, "t", vec!["wrok", "work"]);
        let note = notes.0.create(&["wrok".into(), "work".into()]).unwrap();
        store.set_tag_color("work", Some("#00ff00")).unwrap();

        rename_tag(store.clone(), notes.clone(), bookmarks, "wrok", "work").unwrap();

        assert_eq!(
            colors(&store.tasks().unwrap()[0]),
            [("work", Some("#00ff00"))]
        );
        assert_eq!(notes.0.read(&note.id).unwrap().tags, ["work"]);
        let tags = store.tags();
        assert_eq!(tags.len(), 1);
        assert_eq!(tags[0].relevance, 4); // both Items' Tags, summed
    }

    #[test]
    fn a_filter_lists_its_tasks_as_listed_tasks_and_a_query_is_checked() {
        let folder = Folder::new("filter");
        let store = folder.tasks();
        create(&store, "t", vec!["work"]);
        create(&store, "u", vec![]);
        let filter = store.create_filter("Work", "@work", "", NOW).unwrap();
        let tasks = store
            .filter_groups(&filter.id, NOW)
            .unwrap()
            .remove(0)
            .tasks;
        assert_eq!(tasks.len(), 1);
        assert_eq!(tasks[0].title, "t");
        assert!(matches!(
            store.create_filter("Work", "@work &", "", NOW),
            Err(TasksError::InvalidQuery { .. })
        ));
        let other = store.create_filter("Other", "@x", "", NOW).unwrap();
        let edited = store
            .edit_filter(&other.id, "Home", "@work", "", NOW)
            .unwrap();
        assert_eq!(edited.matches, 1);
        assert!(matches!(
            store.edit_filter(&other.id, "Home", "@work", "@nope", NOW),
            Err(TasksError::InvalidGroupBy { .. })
        ));
        assert!(store.check_group_by("@work").is_none());
        assert!(store.check_group_by("@nope").is_some());
        let grouped = store
            .edit_filter(&other.id, "Home", "*", "@work", NOW)
            .unwrap();
        assert_eq!(grouped.group_by, ["work"]);
        let groups = store.filter_groups(&other.id, NOW).unwrap();
        assert_eq!(groups[1].tag.as_deref(), Some("work"));
        store
            .edit_filter(&other.id, "Home", "@work", "", NOW)
            .unwrap();
        store.move_filter(&other.id, None).unwrap();
        store.move_filter(&other.id, Some(&filter.id)).unwrap();
        assert_eq!(store.filters(NOW).unwrap()[0].title, "Home");
        let first = create(&store, "a", vec!["work"]);
        create(&store, "b", vec!["work"]);
        store
            .move_in_filter(&filter.id, None, &first.id, None, NOW)
            .unwrap();
        let order: Vec<String> = (store
            .filter_groups(&filter.id, NOW)
            .unwrap()
            .remove(0)
            .tasks)
            .into_iter()
            .map(|t| t.title)
            .collect();
        assert_eq!(order.last().map(String::as_str), Some("a"));
        store.delete_filter(&other.id).unwrap();
        assert_eq!(store.filters(NOW).unwrap().len(), 1);
        assert_eq!(store.tasks().unwrap().len(), 4);

        let problem = store.check_query("@a & (").problem.unwrap();
        assert_eq!(
            (problem.position, problem.message.as_str()),
            (6, "Expected @tag, due, ! or (")
        );
        let checked = store.check_query("@work | !@b");
        assert!(checked.problem.is_none());
        assert_eq!(checked.unknown, ["b"]);
    }
}
