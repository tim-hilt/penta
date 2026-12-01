//! The Command Menu surface of the UniFFI library: finds Items across the
//! Contexts as the user types. The rules live in `pkm-command-menu`.
//!
//! Only the Items are given for now; Commands (which `pkm_command_menu` also
//! ranks) are left out until the Apple clients can run them.

use crate::bookmarks::BookmarkStore;
use crate::notes::NoteStore;
use crate::tasks::{TaskQuickAdd, TaskStore};
use pkm_command_menu::{
    Appearance, CommandMenu, Context, Drawing, Entry, Look, MAX_ROWS, Row, Search,
};
use std::sync::{Arc, Mutex, PoisonError};

/// Why a search could not start.
#[derive(Debug, uniffi::Error)]
#[uniffi(flat_error)]
pub enum CommandMenuError {
    Failed(String),
}

impl std::fmt::Display for CommandMenuError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let Self::Failed(message) = self;
        f.write_str(message)
    }
}

/// The Contexts whose Items the Command Menu finds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum CommandContext {
    Tasks,
    Notes,
    Drawings,
    Bookmarks,
}

impl From<Context> for CommandContext {
    fn from(context: Context) -> Self {
        match context {
            Context::Tasks => Self::Tasks,
            Context::Notes => Self::Notes,
            Context::Drawings => Self::Drawings,
            Context::Bookmarks => Self::Bookmarks,
        }
    }
}

impl From<CommandContext> for Context {
    fn from(context: CommandContext) -> Self {
        match context {
            CommandContext::Tasks => Self::Tasks,
            CommandContext::Notes => Self::Notes,
            CommandContext::Drawings => Self::Drawings,
            CommandContext::Bookmarks => Self::Bookmarks,
        }
    }
}

/// A Drawing as the client knows it: Drawings are named, not read here.
#[derive(uniffi::Record)]
pub struct CommandDrawing {
    pub id: String,
    pub name: String,
    /// When it last changed, UTC ISO 8601; empty if unknown.
    pub changed: String,
}

/// An Item found, as one row; see `pkm_command_menu::Row`.
#[derive(uniffi::Record)]
pub struct CommandItem {
    pub context: CommandContext,
    pub id: String,
    /// As stored; blank for a Note without a Title.
    pub title: String,
    /// Around the match, or what to show in place; empty for a Drawing.
    pub snippet: String,
    /// The match in `snippet`, in UTF-16 units: `matched_start` up to `matched_end`.
    pub matched_start: u32,
    pub matched_end: u32,
    /// 1 to 4 for a Task; 0 for any other Item.
    pub priority: u8,
    pub tags: Vec<String>,
}

impl From<Row> for CommandItem {
    fn from(row: Row) -> Self {
        Self {
            context: row.context.into(),
            id: row.id,
            title: row.title,
            matched_start: row.snippet.matched.start as u32,
            matched_end: row.snippet.matched.end as u32,
            snippet: row.snippet.text,
            priority: row.priority.unwrap_or(0),
            tags: row.tags,
        }
    }
}

/// One query of the Command Menu, see `pkm_command_menu::Search`. Names match
/// at once; `step` scans the texts in slices, so that a client can drop the
/// search between them when the next keystroke makes it stale.
#[derive(uniffi::Object)]
pub struct CommandSearch {
    tasks: Arc<TaskStore>,
    notes: Arc<NoteStore>,
    bookmarks: Arc<BookmarkStore>,
    drawings: Vec<Drawing>,
    context: Context,
    /// Shared with the threads of the client: one steps while another reads.
    search: Mutex<Search>,
}

#[uniffi::export]
impl CommandSearch {
    /// Searches the stores for what is typed in `field`. `from` is where the
    /// menu was opened (its Items rank first; `None` outside the Contexts the
    /// menu finds Items in counts as Tasks).
    #[uniffi::constructor]
    pub fn start(
        tasks: Arc<TaskStore>,
        notes: Arc<NoteStore>,
        bookmarks: Arc<BookmarkStore>,
        drawings: Vec<CommandDrawing>,
        from: Option<CommandContext>,
        field: &TaskQuickAdd,
    ) -> Result<Self, CommandMenuError> {
        let drawings: Vec<_> = (drawings.into_iter())
            .map(|d| Drawing {
                id: d.id,
                name: d.name,
                changed: d.changed,
            })
            .collect();
        let context = from.map_or(Context::Tasks, Into::into);
        let search = menu(&tasks, &notes, &bookmarks, &drawings, context)
            .search(&field.quick_add())
            .map_err(|e| CommandMenuError::Failed(e.to_string()))?;
        Ok(Self {
            tasks,
            notes,
            bookmarks,
            drawings,
            context,
            search: Mutex::new(search),
        })
    }

    /// The Items found so far, best first.
    pub fn items(&self) -> Vec<CommandItem> {
        let rows = self.search().rows();
        let items = rows.into_iter().filter_map(|entry| match entry {
            Entry::Item(row) => Some(row.into()),
            Entry::Command { .. } => None,
        });
        items.take(MAX_ROWS).collect()
    }

    /// Whether every text is scanned: nothing more will be added.
    pub fn is_done(&self) -> bool {
        self.search().is_done()
    }

    /// Scans the text of up to `items` more Notes and Bookmarks; `true` while
    /// more are left.
    pub fn step(&self, items: u32) -> bool {
        let menu = menu(
            &self.tasks,
            &self.notes,
            &self.bookmarks,
            &self.drawings,
            self.context,
        );
        self.search().step(&menu, items as usize)
    }
}

impl CommandSearch {
    fn search(&self) -> std::sync::MutexGuard<'_, Search> {
        self.search.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// The menu over the stores, with no Themes, no clipboard and nothing recent.
fn menu<'a>(
    tasks: &'a TaskStore,
    notes: &'a NoteStore,
    bookmarks: &'a BookmarkStore,
    drawings: &'a [Drawing],
    context: Context,
) -> CommandMenu<'a> {
    CommandMenu {
        tasks: &tasks.0,
        notes: &notes.0,
        bookmarks: &bookmarks.0,
        drawings,
        context,
        clipboard: "",
        look: Look {
            themes: &[],
            theme: "",
            appearance: Appearance::System,
        },
        recent: &[],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stores(name: &str) -> (Arc<TaskStore>, Arc<NoteStore>, Arc<BookmarkStore>) {
        let dir =
            std::env::temp_dir().join(format!("pkm-bindings-menu-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let open = |folder: &str| dir.join(folder).to_string_lossy().into_owned();
        (
            Arc::new(TaskStore::open(open("Tasks")).unwrap()),
            Arc::new(NoteStore::open(open("Notes")).unwrap()),
            Arc::new(BookmarkStore::open(open("Bookmarks")).unwrap()),
        )
    }

    fn typed(text: &str) -> TaskQuickAdd {
        let field = TaskQuickAdd::new();
        field.replace(0, text.len() as u32, text.into());
        field
    }

    #[test]
    fn a_note_a_task_and_a_drawing_are_found_by_name_and_a_note_by_its_body() {
        let (tasks, notes, bookmarks) = stores("find");
        tasks.create("Budget call".into(), 4, vec![]).unwrap();
        let note = notes.create(vec![]).unwrap();
        notes
            .edit(note.id.clone(), "Plans".into(), "the budget for May".into())
            .unwrap();
        let drawings = vec![CommandDrawing {
            id: "d1".into(),
            name: "Budget sketch".into(),
            changed: String::new(),
        }];

        let search = CommandSearch::start(
            tasks,
            notes,
            bookmarks,
            drawings,
            Some(CommandContext::Notes),
            &typed("budget"),
        )
        .unwrap();
        while search.step(10) {}

        let found: Vec<_> = (search.items().into_iter())
            .map(|i| (i.context, i.title))
            .collect();
        assert_eq!(
            found,
            [
                (CommandContext::Tasks, "Budget call".to_owned()),
                (CommandContext::Drawings, "Budget sketch".to_owned()),
                (CommandContext::Notes, "Plans".to_owned()),
            ]
        );
        assert!(search.is_done());
        let in_body = search.items().pop().unwrap();
        assert_eq!(in_body.snippet, "the budget for May");
        assert_eq!((in_body.matched_start, in_body.matched_end), (4, 10));
    }

    #[test]
    fn commands_are_not_given() {
        let (tasks, notes, bookmarks) = stores("commands");
        let search =
            CommandSearch::start(tasks, notes, bookmarks, vec![], None, &typed("new")).unwrap();
        assert!(search.items().is_empty());
    }
}
