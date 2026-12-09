//! The Command Menu surface of the UniFFI library: finds Items across the
//! Contexts as the user types. The rules live in `penta-command-menu`.

use crate::bookmarks::BookmarkStore;
use crate::notes::NoteStore;
use crate::tasks::{TaskQuickAdd, TaskStore};
use penta_command_menu::{
    Appearance, Book, Command, CommandMenu, Context, DiskFiles, Drawing, Entry, Look, Row, Search,
    Theme,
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

/// The Appearance setting, as in `penta_command_menu`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum CommandAppearance {
    System,
    Light,
    Dark,
}

impl From<Appearance> for CommandAppearance {
    fn from(appearance: Appearance) -> Self {
        match appearance {
            Appearance::System => Self::System,
            Appearance::Light => Self::Light,
            Appearance::Dark => Self::Dark,
        }
    }
}

impl From<CommandAppearance> for Appearance {
    fn from(appearance: CommandAppearance) -> Self {
        match appearance {
            CommandAppearance::System => Self::System,
            CommandAppearance::Light => Self::Light,
            CommandAppearance::Dark => Self::Dark,
        }
    }
}

/// A Theme as the client knows it: Themes are named, not read here.
#[derive(uniffi::Record)]
pub struct CommandTheme {
    pub id: String,
    pub name: String,
}

/// An Item the user opened lately, named by its Context and ID.
#[derive(uniffi::Record)]
pub struct CommandRecent {
    pub context: CommandContext,
    pub id: String,
}

/// What the client does when a Command row is run; see `penta_command_menu::Command`.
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
    /// Open…: shows the picker that makes a file a Drawing tied to it.
    OpenFile,
    /// Import…: shows the picker that makes a file a Drawing that is a copy.
    ImportFile,
    /// Save As… of the open Drawing.
    SaveAs,
    /// Save a Copy… of the open Drawing.
    SaveACopy,
    GoTo {
        context: CommandContext,
    },
    Settings,
    /// Switches to Tasks and shows the Filter with this id.
    Filter {
        id: String,
    },
    /// Keeps the Theme with this id; previewed while selected.
    Theme {
        id: String,
    },
    /// Keeps the Appearance; previewed while selected.
    Appearance {
        appearance: CommandAppearance,
    },
}

/// A row of the list: a Command to run or an Item to open.
#[derive(uniffi::Enum)]
pub enum CommandRow {
    Command {
        action: CommandAction,
        label: String,
        /// A Theme or Appearance in effect.
        current: bool,
    },
    Item {
        item: CommandItem,
    },
}

/// An Item found, as one row; see `penta_command_menu::Row`.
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

/// One query of the Command Menu, see `penta_command_menu::Search`. Names match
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
    /// The Themes to choose from, Custom ones included.
    pub themes: Vec<CommandTheme>,
    /// The id of the kept Theme.
    pub theme: String,
    /// The kept Appearance.
    pub appearance: CommandAppearance,
    /// The Items opened last on this Device, newest first: listed for an empty field.
    pub recent: Vec<CommandRecent>,
    /// Whether a Drawing is open: Save As… and Save a Copy… are offered then.
    pub drawing_open: bool,
}

/// `CommandOpened` as the core takes it.
struct Inputs {
    drawings: Vec<Drawing>,
    books: Vec<Book>,
    context: Context,
    clipboard: String,
    themes: Vec<Theme>,
    theme: String,
    appearance: Appearance,
    recent: Vec<(Context, String)>,
    drawing_open: bool,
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
            themes: (opened.themes.into_iter())
                .map(|t| Theme {
                    id: t.id,
                    name: t.name,
                })
                .collect(),
            theme: opened.theme,
            appearance: opened.appearance.into(),
            recent: (opened.recent.into_iter())
                .map(|r| (r.context.into(), r.id))
                .collect(),
            drawing_open: opened.drawing_open,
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
        let rows = rows.into_iter().map(|entry| match entry {
            Entry::Item(row) => CommandRow::Item { item: row.into() },
            Entry::Command {
                command,
                label,
                current,
            } => CommandRow::Command {
                action: action(command),
                label,
                current,
            },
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

fn action(command: Command) -> CommandAction {
    match command {
        Command::NewTask(title) => CommandAction::NewTask { title },
        Command::NewNote(title) => CommandAction::NewNote { title },
        Command::NewDrawing(name) => CommandAction::NewDrawing { name },
        Command::SaveBookmark(address) => CommandAction::SaveBookmark { address },
        Command::ImportBook => CommandAction::ImportBook,
        Command::OpenFile => CommandAction::OpenFile,
        Command::ImportFile => CommandAction::ImportFile,
        Command::SaveAs => CommandAction::SaveAs,
        Command::SaveACopy => CommandAction::SaveACopy,
        Command::GoTo(context) => CommandAction::GoTo {
            context: context.into(),
        },
        Command::Settings => CommandAction::Settings,
        Command::Filter(id) => CommandAction::Filter { id },
        Command::Theme(id) => CommandAction::Theme { id },
        Command::Appearance(appearance) => CommandAction::Appearance {
            appearance: appearance.into(),
        },
    }
}

/// The menu over the stores.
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
            themes: &inputs.themes,
            theme: &inputs.theme,
            appearance: inputs.appearance,
        },
        recent: &inputs.recent,
        // Every Apple platform can keep a Drawing in step with a file.
        disk_files: DiskFiles {
            can_keep: true,
            drawing_open: inputs.drawing_open,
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
        recent: Vec<CommandRecent>,
    ) -> CommandSearch {
        let opened = CommandOpened {
            drawings: vec![],
            books,
            from: CommandContext::Tasks,
            clipboard: clipboard.into(),
            themes: vec![CommandTheme {
                id: "dark-sky".into(),
                name: "Dark sky".into(),
            }],
            theme: "dark-sky".into(),
            appearance: CommandAppearance::Dark,
            recent,
            drawing_open: false,
        };
        let search = CommandSearch::start(tasks, notes, bookmarks, opened, &typed(text)).unwrap();
        while search.step(10) {}
        search
    }

    #[test]
    fn a_note_a_task_and_a_drawing_are_found_by_name_and_a_note_by_its_body() {
        let (tasks, notes, bookmarks) = stores("find");
        tasks.create("Budget call".into(), 4, vec![], None).unwrap();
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
            themes: vec![],
            theme: String::new(),
            appearance: CommandAppearance::System,
            recent: vec![],
            drawing_open: false,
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
            let search = start(stores("books"), books(), "", query, vec![]);
            assert_eq!(found(&search), [(CommandContext::Books, "Moby".to_owned())]);
        }
    }

    #[test]
    fn save_as_and_save_a_copy_are_offered_while_a_drawing_is_open() {
        let offered = |drawing_open| {
            let (tasks, notes, bookmarks) = stores("files");
            let opened = CommandOpened {
                drawings: vec![],
                books: vec![],
                from: CommandContext::Drawings,
                clipboard: String::new(),
                themes: vec![],
                theme: String::new(),
                appearance: CommandAppearance::System,
                recent: vec![],
                drawing_open,
            };
            let search =
                CommandSearch::start(tasks, notes, bookmarks, opened, &typed("save")).unwrap();
            (search.rows().into_iter())
                .filter_map(|row| match row {
                    CommandRow::Command { action, .. } => Some(action),
                    CommandRow::Item { .. } => None,
                })
                .collect::<Vec<_>>()
        };
        assert!(!offered(false).contains(&CommandAction::SaveAs));
        assert_eq!(
            offered(true),
            [CommandAction::SaveAs, CommandAction::SaveACopy]
        );
    }

    #[test]
    fn commands_are_given_with_what_they_do() {
        let actions = |text: &str, clipboard: &str| -> Vec<CommandAction> {
            (start(stores("commands"), vec![], clipboard, text, vec![])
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
            actions("save", "https://penta.app/x")[0],
            CommandAction::SaveBookmark {
                address: "https://penta.app/x".into()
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
    fn filters_themes_and_appearances_are_given_with_the_current_ones_marked() {
        let rows = |text: &str| -> Vec<(CommandAction, bool)> {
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
            rows("sky"),
            [(
                CommandAction::Theme {
                    id: "dark-sky".into()
                },
                true
            )]
        );
        assert_eq!(
            rows("appearance: li")[..1],
            [(
                CommandAction::Appearance {
                    appearance: CommandAppearance::Light
                },
                false
            )]
        );
        assert!(rows("appearance: dark")[0].1);
    }

    #[test]
    fn an_empty_field_lists_the_recent_items_that_still_exist_after_the_creation_command() {
        let stores = stores("recent");
        let task = stores.0.create("Call Ann".into(), 4, vec![], None).unwrap();
        let recent = |context, id: &str| CommandRecent {
            context,
            id: id.into(),
        };
        let recent = vec![
            recent(CommandContext::Notes, "gone00000000"),
            recent(CommandContext::Tasks, &task.id),
        ];
        let search = start(stores, vec![], "", "", recent);
        assert_eq!(
            found(&search),
            [(CommandContext::Tasks, "Call Ann".to_owned())]
        );
        assert!(matches!(
            search.rows()[0],
            CommandRow::Command {
                action: CommandAction::NewTask { .. },
                ..
            }
        ));
    }

    #[test]
    fn tags_narrow_the_items() {
        let stores = stores("narrow");
        stores
            .0
            .create("Call Ann".into(), 4, vec!["work".into()], None)
            .unwrap();
        stores.0.create("Call Bob".into(), 4, vec![], None).unwrap();
        let search = start(stores, vec![], "", "call @work", vec![]);
        assert_eq!(
            found(&search),
            [(CommandContext::Tasks, "Call Ann".to_owned())]
        );
    }
}
