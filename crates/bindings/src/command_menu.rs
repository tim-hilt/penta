//! The Command Menu surface of the UniFFI library: finds Items across the
//! Contexts as the user types. The rules live in `pkm-command-menu`.
//!
//! The Commands given are those the Apple clients run; Filters, Themes and
//! Appearances (which `pkm_command_menu` also ranks) are left out until they can.

use crate::bookmarks::BookmarkStore;
use crate::notes::NoteStore;
use crate::tasks::{TaskQuickAdd, TaskStore};
use pkm_command_menu::{
    Appearance, Book, Command, CommandMenu, Context, Drawing, Entry, Look, Row, Search,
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
    Books,
}

impl From<Context> for CommandContext {
    fn from(context: Context) -> Self {
        match context {
            Context::Tasks => Self::Tasks,
            Context::Notes => Self::Notes,
            Context::Drawings => Self::Drawings,
            Context::Bookmarks => Self::Bookmarks,
            Context::Books => Self::Books,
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
            CommandContext::Books => Self::Books,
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

/// A Book as the client knows it: Books are named, not read here.
#[derive(uniffi::Record)]
pub struct CommandBook {
    pub id: String,
    pub title: String,
    pub file_name: String,
    /// Empty if unknown.
    pub author: String,
    /// When it was imported, UTC ISO 8601; empty if unknown.
    pub changed: String,
}

/// What the client does when a Command row is run; see `pkm_command_menu::Command`.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum CommandAction {
    /// The title is Quick Add's, without Shortcuts; blank opens the New Task sheet.
    /// The Priority and Tags are the field's own.
    NewTask {
        title: String,
    },
    /// The Title, blank for none.
    NewNote {
        title: String,
    },
    /// The name, blank for none.
    NewDrawing {
        name: String,
    },
    /// The normalised Address; one Saved already opens its Bookmark.
    SaveBookmark {
        address: String,
    },
    ImportBook,
    GoTo {
        context: CommandContext,
    },
    Settings,
}

/// A row of the list: a Command to run or an Item to open.
#[derive(uniffi::Enum)]
pub enum CommandRow {
    Command {
        action: CommandAction,
        label: String,
    },
    Item {
        item: CommandItem,
    },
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
    inputs: Inputs,
    /// Shared with the threads of the client: one steps while another reads.
    search: Mutex<Search>,
}

/// What the menu is opened with, besides the stores and what is typed.
#[derive(uniffi::Record)]
pub struct CommandOpened {
    /// The Drawings, named by the Gallery.
    pub drawings: Vec<CommandDrawing>,
    /// The Books, named by the Library.
    pub books: Vec<CommandBook>,
    /// Where the menu was opened from: its Items rank first.
    pub from: CommandContext,
    /// The text on the clipboard, empty if none.
    pub clipboard: String,
}

/// `CommandOpened` as the core takes it.
struct Inputs {
    drawings: Vec<Drawing>,
    books: Vec<Book>,
    context: Context,
    clipboard: String,
}

#[uniffi::export]
impl CommandSearch {
    /// Searches the stores for what is typed in `field`, over what `opened` says.
    #[uniffi::constructor]
    pub fn start(
        tasks: Arc<TaskStore>,
        notes: Arc<NoteStore>,
        bookmarks: Arc<BookmarkStore>,
        opened: CommandOpened,
        field: &TaskQuickAdd,
    ) -> Result<Self, CommandMenuError> {
        let inputs = Inputs {
            drawings: (opened.drawings.into_iter())
                .map(|d| Drawing {
                    id: d.id,
                    name: d.name,
                    changed: d.changed,
                })
                .collect(),
            books: (opened.books.into_iter())
                .map(|b| Book {
                    id: b.id,
                    title: b.title,
                    file_name: b.file_name,
                    author: b.author,
                    changed: b.changed,
                })
                .collect(),
            context: opened.from.into(),
            clipboard: opened.clipboard,
        };
        let search = menu(&tasks, &notes, &bookmarks, &inputs)
            .search(&field.quick_add())
            .map_err(|e| CommandMenuError::Failed(e.to_string()))?;
        Ok(Self {
            tasks,
            notes,
            bookmarks,
            inputs,
            search: Mutex::new(search),
        })
    }

    /// The rows found so far, best first: Commands, then the Items.
    pub fn rows(&self) -> Vec<CommandRow> {
        let rows = self.search().rows();
        let rows = rows.into_iter().filter_map(|entry| match entry {
            Entry::Item(row) => Some(CommandRow::Item { item: row.into() }),
            Entry::Command { command, label, .. } => {
                action(command).map(|action| CommandRow::Command { action, label })
            }
        });
        rows.collect()
    }

    /// Whether every text is scanned: nothing more will be added.
    pub fn is_done(&self) -> bool {
        self.search().is_done()
    }

    /// Scans the text of up to `items` more Notes and Bookmarks; `true` while
    /// more are left.
    pub fn step(&self, items: u32) -> bool {
        let menu = menu(&self.tasks, &self.notes, &self.bookmarks, &self.inputs);
        self.search().step(&menu, items as usize)
    }
}

impl CommandSearch {
    fn search(&self) -> std::sync::MutexGuard<'_, Search> {
        self.search.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// The Command the client runs, if it runs it yet.
fn action(command: Command) -> Option<CommandAction> {
    Some(match command {
        Command::NewTask(title) => CommandAction::NewTask { title },
        Command::NewNote(title) => CommandAction::NewNote { title },
        Command::NewDrawing(name) => CommandAction::NewDrawing { name },
        Command::SaveBookmark(address) => CommandAction::SaveBookmark { address },
        Command::ImportBook => CommandAction::ImportBook,
        Command::GoTo(context) => CommandAction::GoTo {
            context: context.into(),
        },
        Command::Settings => CommandAction::Settings,
        Command::Filter(_) | Command::Theme(_) | Command::Appearance(_) => return None,
    })
}

/// The menu over the stores, with no Themes and nothing recent.
fn menu<'a>(
    tasks: &'a TaskStore,
    notes: &'a NoteStore,
    bookmarks: &'a BookmarkStore,
    inputs: &'a Inputs,
) -> CommandMenu<'a> {
    CommandMenu {
        tasks: &tasks.0,
        notes: &notes.0,
        bookmarks: &bookmarks.0,
        drawings: &inputs.drawings,
        books: Some(&inputs.books),
        context: inputs.context,
        clipboard: &inputs.clipboard,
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

    /// The Items among the rows, as `(context, title)`.
    fn found(search: &CommandSearch) -> Vec<(CommandContext, String)> {
        (search.rows().into_iter())
            .filter_map(|row| match row {
                CommandRow::Item { item } => Some((item.context, item.title)),
                CommandRow::Command { .. } => None,
            })
            .collect()
    }

    fn start(
        (tasks, notes, bookmarks): (Arc<TaskStore>, Arc<NoteStore>, Arc<BookmarkStore>),
        books: Vec<CommandBook>,
        clipboard: &str,
        text: &str,
    ) -> CommandSearch {
        let opened = CommandOpened {
            drawings: vec![],
            books,
            from: CommandContext::Tasks,
            clipboard: clipboard.into(),
        };
        let search = CommandSearch::start(tasks, notes, bookmarks, opened, &typed(text)).unwrap();
        while search.step(10) {}
        search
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

        let opened = CommandOpened {
            drawings,
            books: vec![],
            from: CommandContext::Notes,
            clipboard: String::new(),
        };
        let search =
            CommandSearch::start(tasks, notes, bookmarks, opened, &typed("budget")).unwrap();
        while search.step(10) {}

        assert_eq!(
            found(&search),
            [
                (CommandContext::Tasks, "Budget call".to_owned()),
                (CommandContext::Drawings, "Budget sketch".to_owned()),
                (CommandContext::Notes, "Plans".to_owned()),
            ]
        );
        assert!(search.is_done());
        let Some(CommandRow::Item { item: in_body }) = search.rows().pop() else {
            panic!("an Item");
        };
        assert_eq!(in_body.snippet, "the budget for May");
        assert_eq!((in_body.matched_start, in_body.matched_end), (4, 10));
    }

    fn book(id: &str, title: &str, author: &str) -> CommandBook {
        CommandBook {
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
            let search = start(stores("books"), books(), "", query);
            assert_eq!(found(&search), [(CommandContext::Books, "Moby".to_owned())]);
        }
    }

    #[test]
    fn commands_are_given_with_what_they_do() {
        let actions = |text: &str, clipboard: &str| -> Vec<CommandAction> {
            (start(stores("commands"), vec![], clipboard, text)
                .rows()
                .into_iter())
            .filter_map(|row| match row {
                CommandRow::Command { action, .. } => Some(action),
                CommandRow::Item { .. } => None,
            })
            .collect()
        };
        let books = CommandAction::GoTo {
            context: CommandContext::Books,
        };
        assert_eq!(actions("go to books", ""), [books]);
        assert_eq!(actions("import", "")[..1], [CommandAction::ImportBook]);
        assert_eq!(
            actions("save", "https://pkm.app/x")[0],
            CommandAction::SaveBookmark {
                address: "https://pkm.app/x".into()
            }
        );
        assert_eq!(
            actions("zzz", ""),
            [
                CommandAction::NewTask {
                    title: "zzz".into()
                },
                CommandAction::NewNote {
                    title: "zzz".into()
                },
                CommandAction::NewDrawing { name: "zzz".into() },
            ]
        );
    }

    #[test]
    fn commands_that_cannot_be_run_yet_are_left_out() {
        // Matches the Appearance Commands only.
        let search = start(stores("appearance"), vec![], "", "appearance");
        assert!(
            search
                .rows()
                .into_iter()
                .all(|row| matches!(row, CommandRow::Item { .. }))
        );
    }
}
