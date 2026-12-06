//! The Command Menu surface of the wasm exports, see `penta_command_menu`.
//!
//! A search outlives no store: each call is handed the stores as they are now
//! (a Sync may have replaced them), and the client drops a search that the
//! next keystroke made stale.

use crate::bookmarks::BookmarkStore;
use crate::notes::NoteStore;
use crate::tasks::{TaskQuickAdd, TaskStore};
use penta_command_menu::{
    Appearance, Command, CommandMenu, Context, DiskFiles, Drawing, Entry, Look, Search, Theme,
};
use wasm_bindgen::prelude::*;

/// A row of the list: an Item found or a Command to run, see `penta_command_menu::Entry`.
#[wasm_bindgen(getter_with_clone)]
pub struct CommandRow {
    /// `item`, or the Command: `new-task`, `new-note`, `new-drawing`, `save-bookmark`, `open-file`, `import-file`, `save-as`, `save-copy`, `go-to`, `settings`, `filter`, `theme` or `appearance`.
    pub kind: String,
    /// An Item's Context, or the one `go-to` goes to: `tasks`, `notes`, `drawings` or `bookmarks`; empty for the other Commands.
    pub context: String,
    /// An Item's ID; for `new-task`, `new-note` and `new-drawing` the Title or name (blank for none), for `save-bookmark` the Address to Save, for `filter` and `theme` the id, for `appearance` `system`, `light` or `dark`; empty otherwise.
    pub id: String,
    /// An Item's Title (blank for a Note without one), or a Command's name.
    pub title: String,
    /// Around the match, or what to show in place; empty for a Drawing and a Command.
    pub snippet: String,
    /// The match in `snippet`, in UTF-16 units (JavaScript's): `matchedStart` up to `matchedEnd`.
    #[wasm_bindgen(js_name = matchedStart)]
    pub matched_start: u32,
    #[wasm_bindgen(js_name = matchedEnd)]
    pub matched_end: u32,
    /// 1 to 4 for a Task; 0 for any other Item.
    pub priority: u8,
    pub tags: Vec<String>,
    /// A Theme or Appearance in effect.
    pub current: bool,
}

impl From<Entry> for CommandRow {
    fn from(entry: Entry) -> Self {
        let command = |kind: &str, context: &str, id: String, label: String, current: bool| Self {
            kind: kind.to_owned(),
            context: context.to_owned(),
            id,
            title: label,
            snippet: String::new(),
            matched_start: 0,
            matched_end: 0,
            priority: 0,
            tags: Vec::new(),
            current,
        };
        match entry {
            Entry::Item(row) => Self {
                kind: "item".to_owned(),
                context: name_of(row.context).to_owned(),
                id: row.id,
                title: row.title,
                matched_start: row.snippet.matched.start as u32,
                matched_end: row.snippet.matched.end as u32,
                snippet: row.snippet.text,
                priority: row.priority.unwrap_or(0),
                tags: row.tags,
                current: false,
            },
            Entry::Command {
                command: c,
                label,
                current,
            } => match c {
                Command::NewTask(title) => command("new-task", "", title, label, current),
                Command::NewNote(title) => command("new-note", "", title, label, current),
                Command::NewDrawing(name) => command("new-drawing", "", name, label, current),
                Command::SaveBookmark(a) => command("save-bookmark", "", a, label, current),
                // The web has no Books: its menu is never given any.
                Command::ImportBook => command("import-book", "", String::new(), label, current),
                Command::OpenFile => command("open-file", "", String::new(), label, current),
                Command::ImportFile => command("import-file", "", String::new(), label, current),
                Command::SaveAs => command("save-as", "", String::new(), label, current),
                Command::SaveACopy => command("save-copy", "", String::new(), label, current),
                Command::GoTo(c) => command("go-to", name_of(c), String::new(), label, current),
                Command::Settings => command("settings", "", String::new(), label, current),
                Command::Filter(id) => command("filter", "", id, label, current),
                Command::Theme(id) => command("theme", "", id, label, current),
                Command::Appearance(a) => command(
                    "appearance",
                    "",
                    appearance_name(a).to_owned(),
                    label,
                    current,
                ),
            },
        }
    }
}

fn name_of(context: Context) -> &'static str {
    match context {
        Context::Tasks => "tasks",
        Context::Notes => "notes",
        Context::Drawings => "drawings",
        Context::Bookmarks => "bookmarks",
        Context::Books => "books",
    }
}

fn appearance_name(appearance: Appearance) -> &'static str {
    match appearance {
        Appearance::System => "system",
        Appearance::Light => "light",
        Appearance::Dark => "dark",
    }
}

/// One query of the Command Menu, see `penta_command_menu::Search`.
#[wasm_bindgen]
pub struct CommandSearch {
    search: Search,
    inputs: Inputs,
}

/// What the menu is opened with, besides the stores.
#[derive(Clone)]
struct Inputs {
    drawings: Vec<Drawing>,
    themes: Vec<Theme>,
    theme: String,
    appearance: Appearance,
    context: Context,
    clipboard: String,
    recent: Vec<(Context, String)>,
    disk_files: DiskFiles,
}

/// The Context named so (`tasks`, `notes`, `drawings` or `bookmarks`).
fn context_named(name: &str) -> Option<Context> {
    Some(match name {
        "tasks" => Context::Tasks,
        "notes" => Context::Notes,
        "drawings" => Context::Drawings,
        "bookmarks" => Context::Bookmarks,
        _ => return None,
    })
}

#[wasm_bindgen]
pub struct CommandInputs(Inputs);

#[wasm_bindgen]
impl CommandInputs {
    /// Searches start from `context` (`tasks`, `notes`, `drawings` or
    /// `bookmarks`; any other counts as Tasks). `drawings` holds each Drawing
    /// as three entries: its ID, its name and when it changed (UTC ISO 8601,
    /// or empty). `clipboard` is the text on the clipboard, empty if none.
    /// `themes` holds each Theme as two entries (its id and its name), `theme`
    /// the id of the current one and `appearance` is `system`, `light` or `dark`.
    /// `recent` holds the Items opened last, newest first, as two entries each
    /// (their Context and ID). Without `setDiskFiles` no Drawing is open and
    /// the browser cannot keep one in step with a file.
    #[wasm_bindgen(constructor)]
    pub fn new(
        context: &str,
        drawings: Vec<String>,
        clipboard: String,
        themes: Vec<String>,
        theme: String,
        appearance: &str,
        recent: Vec<String>,
    ) -> CommandInputs {
        let context = context_named(context).unwrap_or(Context::Tasks);
        let recent = (recent.as_chunks::<2>().0.iter())
            .filter_map(|r| Some((context_named(&r[0])?, r[1].clone())))
            .collect();
        let drawings = (drawings.as_chunks::<3>().0.iter())
            .map(|d| Drawing {
                id: d[0].clone(),
                name: d[1].clone(),
                changed: d[2].clone(),
            })
            .collect();
        let themes = (themes.as_chunks::<2>().0.iter())
            .map(|t| Theme {
                id: t[0].clone(),
                name: t[1].clone(),
            })
            .collect();
        let appearance = match appearance {
            "light" => Appearance::Light,
            "dark" => Appearance::Dark,
            _ => Appearance::System,
        };
        CommandInputs(Inputs {
            drawings,
            themes,
            theme,
            appearance,
            context,
            clipboard,
            recent,
            disk_files: DiskFiles::default(),
        })
    }

    /// Says whether the browser can keep a Drawing in step with a file (Open…
    /// and Save As… are offered) and whether a Drawing is open (Save As… and
    /// Save a Copy… are offered).
    #[wasm_bindgen(js_name = setDiskFiles)]
    pub fn set_disk_files(&mut self, can_keep: bool, drawing_open: bool) {
        self.0.disk_files = DiskFiles {
            can_keep,
            drawing_open,
        };
    }
}

/// The menu over the stores as they are now.
fn menu<'a>(
    (tasks, notes, bookmarks): (&'a TaskStore, &'a NoteStore, &'a BookmarkStore),
    inputs: &'a Inputs,
) -> CommandMenu<'a> {
    CommandMenu {
        tasks: &tasks.tasks,
        notes: &notes.notes,
        bookmarks: &bookmarks.bookmarks,
        drawings: &inputs.drawings,
        books: None,
        context: inputs.context,
        clipboard: &inputs.clipboard,
        look: Look {
            themes: &inputs.themes,
            theme: &inputs.theme,
            appearance: inputs.appearance,
        },
        recent: &inputs.recent,
        disk_files: inputs.disk_files,
    }
}

#[wasm_bindgen]
impl CommandSearch {
    /// Searches for what is typed in `field` over `inputs`, with the Commands
    /// and name matches found.
    #[wasm_bindgen(constructor)]
    pub fn new(
        tasks: &TaskStore,
        notes: &NoteStore,
        bookmarks: &BookmarkStore,
        inputs: &CommandInputs,
        field: &TaskQuickAdd,
    ) -> Result<CommandSearch, JsError> {
        let inputs = inputs.0.clone();
        let search = menu((tasks, notes, bookmarks), &inputs)
            .search(&field.0)
            .map_err(|e| JsError::new(&e.to_string()))?;
        Ok(Self { search, inputs })
    }

    /// The rows found so far, best first.
    pub fn rows(&self) -> Vec<CommandRow> {
        self.search.rows().into_iter().map(Into::into).collect()
    }

    /// Whether every text is scanned.
    #[wasm_bindgen(js_name = isDone)]
    pub fn is_done(&self) -> bool {
        self.search.is_done()
    }

    /// Scans the text of up to `items` more Notes and Bookmarks of the stores
    /// this search was started with; `true` while more are left.
    pub fn step(
        &mut self,
        tasks: &TaskStore,
        notes: &NoteStore,
        bookmarks: &BookmarkStore,
        items: u32,
    ) -> bool {
        let Self { search, inputs } = self;
        search.step(&menu((tasks, notes, bookmarks), inputs), items as usize)
    }
}
