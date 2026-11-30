//! The Command Menu surface of the wasm exports, see `pkm_command_menu`.
//!
//! A search outlives no store: each call is handed the stores as they are now
//! (a Sync may have replaced them), and the client drops a search that the
//! next keystroke made stale.

use crate::bookmarks::BookmarkStore;
use crate::notes::NoteStore;
use crate::tasks::TaskStore;
use pkm_command_menu::{CommandMenu, Context, Drawing, Row, Search};
use wasm_bindgen::prelude::*;

/// An Item found, see `pkm_command_menu::Row`.
#[wasm_bindgen(getter_with_clone)]
pub struct CommandRow {
    /// `tasks`, `notes`, `drawings` or `bookmarks`.
    pub context: String,
    pub id: String,
    pub title: String,
    /// Around the match, or what to show in place; empty for a Drawing.
    pub snippet: String,
    /// The match in `snippet`, in UTF-16 units (JavaScript's): `matchedStart` up to `matchedEnd`.
    #[wasm_bindgen(js_name = matchedStart)]
    pub matched_start: u32,
    #[wasm_bindgen(js_name = matchedEnd)]
    pub matched_end: u32,
    /// 1 to 4 for a Task; 0 for any other Item.
    pub priority: u8,
    pub tags: Vec<String>,
}

impl From<Row> for CommandRow {
    fn from(row: Row) -> Self {
        Self {
            context: name_of(row.context).to_owned(),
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

fn name_of(context: Context) -> &'static str {
    match context {
        Context::Tasks => "tasks",
        Context::Notes => "notes",
        Context::Drawings => "drawings",
        Context::Bookmarks => "bookmarks",
    }
}

/// One query of the Command Menu, see `pkm_command_menu::Search`.
#[wasm_bindgen]
pub struct CommandSearch {
    search: Search,
    drawings: Vec<Drawing>,
    context: Context,
}

/// The menu over the stores as they are now.
fn menu<'a>(
    (tasks, notes, bookmarks): (&'a TaskStore, &'a NoteStore, &'a BookmarkStore),
    drawings: &'a [Drawing],
    context: Context,
) -> CommandMenu<'a> {
    CommandMenu {
        tasks: &tasks.tasks,
        notes: &notes.notes,
        bookmarks: &bookmarks.bookmarks,
        drawings,
        context,
    }
}

#[wasm_bindgen]
impl CommandSearch {
    /// Searches `query` from `context` (`tasks`, `notes`, `drawings` or
    /// `bookmarks`; any other counts as Tasks), with the name matches found.
    /// `drawings` holds each Drawing as three entries: its ID, its name and
    /// when it changed (UTC ISO 8601, or empty).
    #[wasm_bindgen(constructor)]
    pub fn new(
        tasks: &TaskStore,
        notes: &NoteStore,
        bookmarks: &BookmarkStore,
        drawings: Vec<String>,
        context: &str,
        query: &str,
    ) -> Result<CommandSearch, JsError> {
        let context = match context {
            "notes" => Context::Notes,
            "drawings" => Context::Drawings,
            "bookmarks" => Context::Bookmarks,
            _ => Context::Tasks,
        };
        let drawings: Vec<Drawing> = (drawings.as_chunks::<3>().0.iter())
            .map(|d| Drawing {
                id: d[0].clone(),
                name: d[1].clone(),
                changed: d[2].clone(),
            })
            .collect();
        let search = menu((tasks, notes, bookmarks), &drawings, context)
            .search(query)
            .map_err(|e| JsError::new(&e.to_string()))?;
        Ok(Self {
            search,
            drawings,
            context,
        })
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
        let Self {
            search,
            drawings,
            context,
        } = self;
        search.step(
            &menu((tasks, notes, bookmarks), drawings, *context),
            items as usize,
        )
    }
}
