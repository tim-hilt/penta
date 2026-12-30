//! The Command Menu (`interface/command_menu.bind`, ADR-0049): finds Items across the
//! Contexts as the user types. The rules live in `penta-command-menu`; this holds what the
//! interface adds: the rows as one flat list and the search with its stores.

use crate::bookmarks::BookmarkStore;
use crate::notes::NoteStore;
use crate::tasks::{TaskQuickAdd, TaskStore};
use penta_command_menu::{
    Appearance, Book, Command, CommandMenu, Context, DiskFiles, Drawing, Entry, Row, Search,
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
    /// The Books, named by the Library.
    pub books: Vec<Book>,
    /// Where the menu was opened from: its Items rank first.
    pub from: Context,
    pub clipboard: String,
    pub appearance: Appearance,
    /// The Items opened last on this Device, newest first.
    pub recent: Vec<CommandRecent>,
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
    /// Shared with the threads of the client: one steps while another reads.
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
        tasks: &tasks.0,
        notes: &notes.0,
        bookmarks: &bookmarks.0,
        drawings: &opened.drawings,
        books: Some(&opened.books),
        context: opened.from,
        clipboard: &opened.clipboard,
        appearance: opened.appearance,
        recent,
        // Every Apple platform can keep a Drawing in step with a file.
        disk_files: DiskFiles {
            can_keep: true,
            drawing_open: opened.drawing_open,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stores(name: &str) -> (Arc<TaskStore>, Arc<NoteStore>, Arc<BookmarkStore>) {
        let dir =
            std::env::temp_dir().join(format!("penta-bindings-menu-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let open = |folder: &str| dir.join(folder).to_string_lossy().into_owned();
        (
            Arc::new(TaskStore::open(&open("Tasks")).unwrap()),
            Arc::new(NoteStore::open(&open("Notes")).unwrap()),
            Arc::new(BookmarkStore::open(&open("Bookmarks")).unwrap()),
        )
    }

    fn typed(text: &str) -> TaskQuickAdd {
        let field = TaskQuickAdd::new();
        field.replace(0, text.len() as u32, text);
        field
    }

    /// The Items among the rows, as `(context, title)`.
    fn found(search: &CommandSearch) -> Vec<(Context, String)> {
        (search.rows().into_iter())
            .filter_map(|row| match row {
                CommandRow::Item { item } => Some((item.context, item.title)),
                CommandRow::Command { .. } => None,
            })
            .collect()
    }

    fn start(
        (tasks, notes, bookmarks): (Arc<TaskStore>, Arc<NoteStore>, Arc<BookmarkStore>),
        books: Vec<Book>,
        clipboard: &str,
        text: &str,
        recent: Vec<CommandRecent>,
    ) -> CommandSearch {
        let opened = CommandOpened {
            drawings: vec![],
            books,
            from: Context::Tasks,
            clipboard: clipboard.into(),
            appearance: Appearance::Dark,
            recent,
            drawing_open: false,
        };
        let search =
            CommandSearch::start(tasks, notes, bookmarks, opened, Arc::new(typed(text))).unwrap();
        while search.step(10) {}
        search
    }

    #[test]
    fn a_note_a_task_and_a_drawing_are_found_by_name_and_a_note_by_its_body() {
        let (tasks, notes, bookmarks) = stores("find");
        tasks.create("Budget call", 4, vec![], None, "").unwrap();
        let note = notes.create(vec![]).unwrap();
        notes.edit(&note.id, "Plans", "the budget for May").unwrap();
        let drawings = vec![Drawing {
            id: "d1".into(),
            name: "Budget sketch".into(),
            changed: String::new(),
        }];

        let opened = CommandOpened {
            drawings,
            books: vec![],
            from: Context::Notes,
            clipboard: String::new(),
            appearance: Appearance::System,
            recent: vec![],
            drawing_open: false,
        };
        let search =
            CommandSearch::start(tasks, notes, bookmarks, opened, Arc::new(typed("budget")))
                .unwrap();
        while search.step(10) {}

        assert_eq!(
            found(&search),
            [
                (Context::Tasks, "Budget call".to_owned()),
                (Context::Drawings, "Budget sketch".to_owned()),
                (Context::Notes, "Plans".to_owned()),
            ]
        );
        assert!(search.is_done());
        let Some(CommandRow::Item { item: in_body }) = search.rows().pop() else {
            panic!("an Item");
        };
        assert_eq!(in_body.snippet, "the budget for May");
        assert_eq!((in_body.matched_start, in_body.matched_end), (4, 10));
    }

    fn book(id: &str, title: &str, author: &str) -> Book {
        Book {
            id: id.into(),
            title: title.into(),
            file_name: format!("{id}.epub"),
            author: author.into(),
            changed: String::new(),
        }
    }

    #[test]
    fn books_are_found_by_title_file_name_and_author() {
        let books = || vec![book("walden", "Moby", "Thoreau")];
        for query in ["moby", "walden", "thoreau"] {
            let search = start(stores("books"), books(), "", query, vec![]);
            assert_eq!(found(&search), [(Context::Books, "Moby".to_owned())]);
        }
    }

    #[test]
    fn save_as_and_save_a_copy_are_offered_while_a_drawing_is_open() {
        let offered = |drawing_open| {
            let (tasks, notes, bookmarks) = stores("files");
            let opened = CommandOpened {
                drawings: vec![],
                books: vec![],
                from: Context::Drawings,
                clipboard: String::new(),
                appearance: Appearance::System,
                recent: vec![],
                drawing_open,
            };
            let search =
                CommandSearch::start(tasks, notes, bookmarks, opened, Arc::new(typed("save")))
                    .unwrap();
            (search.rows().into_iter())
                .filter_map(|row| match row {
                    CommandRow::Command { action, .. } => Some(action),
                    CommandRow::Item { .. } => None,
                })
                .collect::<Vec<_>>()
        };
        assert!(!offered(false).contains(&Command::SaveAs));
        assert_eq!(offered(true), [Command::SaveAs, Command::SaveACopy]);
    }

    #[test]
    fn commands_are_given_with_what_they_do() {
        let actions = |text: &str, clipboard: &str| -> Vec<Command> {
            (start(stores("commands"), vec![], clipboard, text, vec![])
                .rows()
                .into_iter())
            .filter_map(|row| match row {
                CommandRow::Command { action, .. } => Some(action),
                CommandRow::Item { .. } => None,
            })
            .collect()
        };
        let books = Command::GoTo(Context::Books);
        assert_eq!(actions("go to books", ""), [books]);
        assert_eq!(actions("import", "")[..1], [Command::ImportBook]);
        assert_eq!(
            actions("save", "https://penta.app/x")[0],
            Command::SaveBookmark("https://penta.app/x".into())
        );
        assert_eq!(
            actions("zzz", ""),
            [
                Command::NewTask("zzz".into()),
                Command::NewNote("zzz".into()),
                Command::NewDrawing("zzz".into()),
            ]
        );
    }

    #[test]
    fn filters_and_appearances_are_given_with_the_current_one_marked() {
        let rows = |text: &str| -> Vec<(Command, bool)> {
            (start(stores("looks"), vec![], "", text, vec![])
                .rows()
                .into_iter())
            .filter_map(|row| match row {
                CommandRow::Command {
                    action, current, ..
                } => Some((action, current)),
                CommandRow::Item { .. } => None,
            })
            .collect()
        };
        assert_eq!(
            rows("appearance: li")[..1],
            [(Command::Appearance(Appearance::Light), false)]
        );
        assert!(rows("appearance: dark")[0].1);
    }

    #[test]
    fn an_empty_field_lists_the_recent_items_that_still_exist_after_the_creation_command() {
        let stores = stores("recent");
        let task = stores.0.create("Call Ann", 4, vec![], None, "").unwrap();
        let recent = |context, id: &str| CommandRecent {
            context,
            id: id.into(),
        };
        let recent = vec![
            recent(Context::Notes, "gone00000000"),
            recent(Context::Tasks, &task.id),
        ];
        let search = start(stores, vec![], "", "", recent);
        assert_eq!(found(&search), [(Context::Tasks, "Call Ann".to_owned())]);
        assert!(matches!(
            search.rows()[0],
            CommandRow::Command {
                action: Command::NewTask(_),
                ..
            }
        ));
    }

    #[test]
    fn tags_narrow_the_items() {
        let stores = stores("narrow");
        stores
            .0
            .create("Call Ann", 4, vec!["work"], None, "")
            .unwrap();
        stores.0.create("Call Bob", 4, vec![], None, "").unwrap();
        let search = start(stores, vec![], "", "call @work", vec![]);
        assert_eq!(found(&search), [(Context::Tasks, "Call Ann".to_owned())]);
    }
}
