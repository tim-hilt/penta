//! The Command Menu of the web app (`interface/command_menu.bind`), mirroring
//! `crates/bindings/src/command_menu.rs`: the rows as one flat list and the search with its
//! stores. The rules live in `penta-command-menu`. A search holds the stores it was started with,
//! so a Sync that replaces them needs a new search; the client drops one that the next
//! keystroke made stale.

use crate::bookmarks::BookmarkStore;
use crate::notes::NoteStore;
use crate::tasks::{TaskQuickAdd, TaskStore};
use penta_command_menu::{
    Appearance, Command, CommandMenu, Context, DiskFiles, Drawing, Entry, Row, Search,
};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

/// Why a search could not start.
#[derive(Debug)]
pub enum CommandMenuError {
    Failed { message: String },
}

impl std::fmt::Display for CommandMenuError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let Self::Failed { message } = self;
        f.write_str(message)
    }
}

/// An Item the user opened lately, named by its Context and ID.
pub struct CommandRecent {
    pub context: Context,
    pub id: String,
}

/// A row of the list: a Command to run or an Item to open.
pub enum CommandRow {
    Command {
        action: Command,
        label: String,
        /// The Appearance in effect.
        current: bool,
    },
    Item {
        item: CommandItem,
    },
}

/// An Item found, as one row; see `penta_command_menu::Row`.
pub struct CommandItem {
    pub context: Context,
    pub id: String,
    pub title: String,
    pub snippet: String,
    /// The match in `snippet`, in UTF-16 units.
    pub matched_start: u32,
    pub matched_end: u32,
    /// 1 to 4 for a Task; 0 for any other Item.
    pub priority: u8,
    pub tags: Vec<String>,
}

impl From<Row> for CommandItem {
    fn from(row: Row) -> Self {
        Self {
            context: row.context,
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

impl From<Entry> for CommandRow {
    fn from(entry: Entry) -> Self {
        match entry {
            Entry::Item(row) => Self::Item { item: row.into() },
            Entry::Command {
                command,
                label,
                current,
            } => Self::Command {
                action: command,
                label,
                current,
            },
        }
    }
}

/// What the menu is opened with, besides the stores and what is typed.
pub struct CommandOpened {
    /// The Drawings, named by the Gallery.
    pub drawings: Vec<Drawing>,
    /// Where the menu was opened from: its Items rank first.
    pub from: Context,
    pub clipboard: String,
    pub appearance: Appearance,
    /// The Items opened last on this Device, newest first.
    pub recent: Vec<CommandRecent>,
    /// Whether the browser can keep a Drawing in step with a file.
    pub can_keep: bool,
    pub drawing_open: bool,
}

/// One query of the Command Menu, see `penta_command_menu::Search`. Names match
/// at once; `step` scans the texts in slices, so that a client can drop the
/// search between them when the next keystroke makes it stale.
pub struct CommandSearch {
    tasks: Arc<TaskStore>,
    notes: Arc<NoteStore>,
    bookmarks: Arc<BookmarkStore>,
    opened: CommandOpened,
    /// `opened.recent` as the core takes it.
    recent: Vec<(Context, String)>,
    /// Objects are `Sync`; the client is single-threaded, so the lock is never contended.
    search: Mutex<Search>,
}

impl CommandSearch {
    /// Searches the stores for what is typed in `field`, over what `opened` says.
    pub fn start(
        tasks: Arc<TaskStore>,
        notes: Arc<NoteStore>,
        bookmarks: Arc<BookmarkStore>,
        mut opened: CommandOpened,
        field: Arc<TaskQuickAdd>,
    ) -> Result<Self, CommandMenuError> {
        let recent: Vec<(Context, String)> = std::mem::take(&mut opened.recent)
            .into_iter()
            .map(|r| (r.context, r.id))
            .collect();
        let search = menu(&tasks, &notes, &bookmarks, &opened, &recent)
            .search(&field.quick_add())
            .map_err(|e| CommandMenuError::Failed {
                message: e.to_string(),
            })?;
        Ok(Self {
            tasks,
            notes,
            bookmarks,
            opened,
            recent,
            search: Mutex::new(search),
        })
    }

    /// The rows found so far, best first: Commands, then the Items.
    pub fn rows(&self) -> Vec<CommandRow> {
        (self.search().rows().into_iter())
            .map(CommandRow::from)
            .collect()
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
            &self.opened,
            &self.recent,
        );
        self.search().step(&menu, items as usize)
    }

    fn search(&self) -> MutexGuard<'_, Search> {
        self.search.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// The menu over the stores.
fn menu<'a>(
    tasks: &'a TaskStore,
    notes: &'a NoteStore,
    bookmarks: &'a BookmarkStore,
    opened: &'a CommandOpened,
    recent: &'a [(Context, String)],
) -> CommandMenu<'a> {
    CommandMenu {
        tasks: &tasks.tasks,
        notes: &notes.notes,
        bookmarks: &bookmarks.bookmarks,
        drawings: &opened.drawings,
        books: None,
        context: opened.from,
        clipboard: &opened.clipboard,
        appearance: opened.appearance,
        recent,
        disk_files: DiskFiles {
            can_keep: opened.can_keep,
            drawing_open: opened.drawing_open,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn start(text: &str, can_keep: bool, drawing_open: bool) -> CommandSearch {
        let field = TaskQuickAdd::new();
        field.replace(0, 0, text);
        let tasks = Arc::new(TaskStore::new());
        tasks.create("Budget call", 4, vec![], None, None).unwrap();
        let opened = CommandOpened {
            drawings: vec![Drawing {
                id: "d1".into(),
                name: "Budget sketch".into(),
                changed: String::new(),
            }],
            from: Context::Notes,
            clipboard: String::new(),
            appearance: Appearance::System,
            recent: vec![],
            can_keep,
            drawing_open,
        };
        let notes = Arc::new(NoteStore::new());
        let bookmarks = Arc::new(BookmarkStore::new());
        CommandSearch::start(tasks, notes, bookmarks, opened, Arc::new(field)).unwrap()
    }

    fn actions(search: &CommandSearch) -> Vec<Command> {
        (search.rows().into_iter())
            .filter_map(|row| match row {
                CommandRow::Command { action, .. } => Some(action),
                CommandRow::Item { .. } => None,
            })
            .collect()
    }

    #[test]
    fn tasks_and_drawings_are_found_by_name() {
        let search = start("budget", false, false);
        while search.step(10) {}
        let found: Vec<_> = (search.rows().into_iter())
            .filter_map(|row| match row {
                CommandRow::Item { item } => Some((item.context, item.title)),
                CommandRow::Command { .. } => None,
            })
            .collect();
        assert_eq!(
            found,
            [
                (Context::Tasks, "Budget call".to_owned()),
                (Context::Drawings, "Budget sketch".to_owned())
            ]
        );
        assert!(search.is_done());
    }

    #[test]
    fn open_is_offered_only_where_the_browser_can_keep_a_file() {
        assert!(!actions(&start("open", false, false)).contains(&Command::OpenFile));
        assert!(actions(&start("open", true, false)).contains(&Command::OpenFile));
    }

    #[test]
    fn save_as_and_save_a_copy_are_offered_while_a_drawing_is_open() {
        assert!(!actions(&start("save", true, false)).contains(&Command::SaveAs));
        assert_eq!(
            actions(&start("save", true, true)),
            [Command::SaveAs, Command::SaveACopy]
        );
    }
}
