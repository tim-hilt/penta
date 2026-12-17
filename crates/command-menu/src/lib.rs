//! The Command Menu: one query finds Items across the Contexts, ranked.
//!
//! Names (Titles, Drawing names) match at once; text matches follow as the
//! scan of the files goes on in slices (`Search::step`), so that a client can
//! yield to input between them and drop a `Search` the next keystroke makes
//! stale. Matching is `penta-search`'s. Owns every rule; clients draw the rows
//! and run the Commands.

use penta_bookmarks::{Bookmarks, normalise};
use penta_notes::Notes;
use penta_search::{Needle, Snippet, start_of};
use penta_tasks::{QuickAdd, Tasks};
use std::cmp::Reverse;
use std::io;

/// How many rows a `Search` gives: more are no use in a list to scan.
pub const MAX_ROWS: usize = 50;

/// The Contexts whose Items the Command Menu finds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Context {
    Tasks,
    Notes,
    Drawings,
    Bookmarks,
    Books,
}

/// A Drawing as the client knows it: Drawings are not read here, only named.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Drawing {
    pub id: String,
    pub name: String,
    /// When it last changed, as UTC ISO 8601; empty if unknown.
    pub changed: String,
}

/// A Book as the client knows it: Books are not read here, only named. Their
/// texts are not searched.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Book {
    pub id: String,
    pub title: String,
    pub file_name: String,
    /// Empty if unknown.
    pub author: String,
    /// When it was imported, as UTC ISO 8601; empty if unknown.
    pub changed: String,
}

/// The Appearance setting: follow the system, or always Light or Dark.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Appearance {
    System,
    Light,
    Dark,
}

impl Appearance {
    const ALL: [Appearance; 3] = [Appearance::System, Appearance::Light, Appearance::Dark];

    fn name(self) -> &'static str {
        match self {
            Appearance::System => "System",
            Appearance::Light => "Light",
            Appearance::Dark => "Dark",
        }
    }
}

/// A Theme as the client knows it: provided and Custom ones are not read here, only named.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Theme {
    pub id: String,
    pub name: String,
}

/// The look in effect on this Device, and the Themes to choose from.
#[derive(Debug, Clone, Copy)]
pub struct Look<'a> {
    pub themes: &'a [Theme],
    /// The id of the current Theme.
    pub theme: &'a str,
    pub appearance: Appearance,
}

/// What the client can do with Disk Files and Drawings right now: decides which of their
/// Commands are offered.
#[derive(Debug, Clone, Copy, Default)]
pub struct DiskFiles {
    /// Whether a Drawing can be kept in step with a file: Open… and Save As… work. Not so in
    /// Safari and Firefox, which can Import and Save a Copy only.
    pub can_keep: bool,
    /// Whether a Drawing is open, which Save As… and Save a Copy… act on.
    pub drawing_open: bool,
}

impl DiskFiles {
    /// The Commands that work, in the order they are offered.
    fn commands(self) -> impl Iterator<Item = (Command, &'static str)> {
        [
            (self.can_keep, Command::OpenFile, "Open…"),
            (true, Command::ImportFile, "Import…"),
            (
                self.can_keep && self.drawing_open,
                Command::SaveAs,
                "Save As…",
            ),
            (self.drawing_open, Command::SaveACopy, "Save a Copy…"),
        ]
        .into_iter()
        .filter_map(|(offered, command, name)| offered.then_some((command, name)))
    }
}

/// What the Command Menu searches, as the client opened it.
pub struct CommandMenu<'a> {
    pub tasks: &'a Tasks,
    pub notes: &'a Notes,
    pub bookmarks: &'a Bookmarks,
    pub drawings: &'a [Drawing],
    /// The Library; `None` where the client has no Books (the web), which
    /// leaves out their Commands as well as their Items.
    pub books: Option<&'a [Book]>,
    /// Where the Command Menu was opened from: its Items rank first.
    pub context: Context,
    /// What the clipboard holds as text; empty if nothing.
    pub clipboard: &'a str,
    pub look: Look<'a>,
    pub disk_files: DiskFiles,
    /// The Items opened last, newest first, as `(Context, Item ID)`: what an
    /// empty field shows. One that is gone is left out.
    pub recent: &'a [(Context, String)],
}

/// What the client does when a Command row is run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    /// Adds a Task titled so, with the Priority and Tags of the field's Quick
    /// Add; a blank Title opens the New Task sheet instead.
    NewTask(String),
    /// Creates a Note titled so (blank for none) and opens it.
    NewNote(String),
    /// Creates a Drawing named so (blank for none) and opens it.
    NewDrawing(String),
    /// Saves the Address (normalised); one Saved already opens its Bookmark.
    SaveBookmark(String),
    /// Opens the system's file picker, then shows the Books.
    ImportBook,
    /// Opens the picker of Open…: a `.excalidraw` file becomes a Drawing tied to it.
    OpenFile,
    /// Opens the picker of Import…: a `.excalidraw` file becomes a Drawing that is a copy.
    ImportFile,
    /// Writes the open Drawing to a picked file and ties it.
    SaveAs,
    /// Writes a one-off copy of the open Drawing to a picked file.
    SaveACopy,
    GoTo(Context),
    Settings,
    /// Switches to Tasks and shows the Filter with this id.
    Filter(String),
    /// Keeps the Theme with this id. Moving onto the row previews it, until the client reverts.
    Theme(String),
    /// Keeps the Appearance. Previewed like a Theme.
    Appearance(Appearance),
}

/// One row of the list: a Command to run or an Item to open.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Entry {
    /// `current`: a Theme or Appearance that is in effect.
    Command {
        command: Command,
        label: String,
        current: bool,
    },
    Item(Row),
}

/// An Item found, as one row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub context: Context,
    pub id: String,
    /// As stored; blank for a Note without a Title.
    pub title: String,
    /// Where it matched in its text, or what to show in place: empty for a
    /// Drawing; no match marked where the name matched.
    pub snippet: Snippet,
    /// Tasks only.
    pub priority: Option<u8>,
    pub tags: Vec<String>,
}

/// A row with what ranks it.
struct Hit {
    row: Row,
    name_matched: bool,
    /// When it last changed, as UTC ISO 8601.
    changed: String,
}

/// One query, partly answered: `rows` gives what is found so far.
pub struct Search {
    query: String,
    context: Context,
    /// The rows before the hits, in order: the Commands that match and, for an
    /// empty field, the recently opened Items.
    leading: Vec<Entry>,
    hits: Vec<Hit>,
    /// The Notes and Bookmarks whose text is still to scan.
    notes: Vec<String>,
    bookmarks: Vec<String>,
}

/// How many Commands head the list.
const MAX_COMMANDS: usize = 3;

/// The Address that `text` is, if it is one: with a scheme, or a host with a
/// dot (`penta.app/x`), so that plain words are not.
fn address_of(text: &str) -> Option<String> {
    let text = text.trim();
    if text.contains("://") {
        return normalise(text);
    }
    let host = text.split(['/', '?']).next().unwrap_or("");
    let dotted = host.contains('.') && !host.starts_with('.') && !host.ends_with('.');
    if !dotted || text.contains(char::is_whitespace) {
        return None;
    }
    normalise(&format!("https://{text}"))
}

/// A Command row: what it does, its name, and whether it is the look in effect.
fn entry((command, label, current): (Command, String, bool)) -> Entry {
    Entry::Command {
        command,
        label,
        current,
    }
}

impl CommandMenu<'_> {
    /// The Commands for `title`, the field's text without Shortcuts, three at
    /// most: for a blank one, the creation Command of the current Context;
    /// else Save first for an Address typed, then those whose name matches
    /// (Save with the clipboard's Address among them). A creation Command
    /// found by its name carries no text: what is typed is its name.
    fn commands(&self, title: &str) -> io::Result<Vec<Entry>> {
        let title = title.trim();
        let named = |command, name: &str| (command, name.to_owned(), false);
        let save = |address| named(Command::SaveBookmark(address), "Save Bookmark");
        let clipboard = address_of(self.clipboard).map(save);
        let blank = String::new;
        if title.is_empty() {
            let creation = match self.context {
                Context::Tasks => Some(named(Command::NewTask(blank()), "New Task")),
                Context::Notes => Some(named(Command::NewNote(blank()), "New Note")),
                Context::Drawings => Some(named(Command::NewDrawing(blank()), "New Drawing")),
                Context::Bookmarks => clipboard,
                Context::Books => Some((Command::ImportBook, "Import Book".to_owned(), false)),
            };
            return Ok(creation.into_iter().map(entry).collect());
        }
        let typed = address_of(title).map(save);
        let look = self.look;
        let library = (self.books.is_some()).then(|| {
            [
                named(Command::ImportBook, "Import Book"),
                named(Command::GoTo(Context::Books), "Go to Books"),
            ]
        });
        let fixed = [
            named(Command::NewTask(blank()), "New Task"),
            named(Command::NewNote(blank()), "New Note"),
            named(Command::NewDrawing(blank()), "New Drawing"),
            named(Command::GoTo(Context::Tasks), "Go to Tasks"),
            named(Command::GoTo(Context::Notes), "Go to Notes"),
            named(Command::GoTo(Context::Drawings), "Go to Drawings"),
            named(Command::GoTo(Context::Bookmarks), "Go to Bookmarks"),
            named(Command::Settings, "Settings"),
        ]
        .into_iter()
        .chain(library.into_iter().flatten())
        .chain(self.disk_files.commands().map(|(c, name)| named(c, name)));
        let filters = (self.tasks.filter_titles()?.into_iter())
            .map(|(id, title)| (Command::Filter(id), title, false));
        let themes = (look.themes.iter()).map(|t| {
            (
                Command::Theme(t.id.clone()),
                t.name.clone(),
                t.id == look.theme,
            )
        });
        let appearances = Appearance::ALL.map(|a| {
            let name = format!("Appearance: {}", a.name());
            (Command::Appearance(a), name, a == look.appearance)
        });
        let needle = Needle::new(title);
        let matching = (clipboard.filter(|_| typed.is_none()).into_iter())
            .chain(fixed)
            .chain(filters)
            .chain(themes)
            .chain(appearances)
            .filter(|(_, name, _)| needle.as_ref().is_some_and(|n| n.find(name).is_some()));
        Ok((typed.into_iter().chain(matching).take(MAX_COMMANDS))
            .map(entry)
            .collect())
    }

    /// The `recent` Items that still exist, as rows, in order.
    fn recent_items(&self) -> io::Result<Vec<Entry>> {
        let has = |context| self.recent.iter().any(|(c, _)| *c == context);
        let tasks = if has(Context::Tasks) {
            self.tasks.rows()?
        } else {
            Vec::new()
        };
        let notes = if has(Context::Notes) {
            self.notes.list()?
        } else {
            Vec::new()
        };
        let bookmarks = if has(Context::Bookmarks) {
            self.bookmarks.list()?
        } else {
            Vec::new()
        };
        let books = self.books.unwrap_or_default();
        let item = |context, id: &str, title: String, preview: &str, priority, tags| {
            Entry::Item(Row {
                context,
                id: id.to_owned(),
                title,
                snippet: start_of(preview),
                priority,
                tags,
            })
        };
        Ok(self
            .recent
            .iter()
            .filter_map(|(context, id)| match context {
                Context::Tasks => tasks.iter().find(|r| r.task.id == *id).map(|r| {
                    let t = &r.task;
                    item(
                        *context,
                        id,
                        t.plain_title(),
                        &t.description,
                        Some(t.priority),
                        t.tags.clone(),
                    )
                }),
                Context::Notes => notes.iter().find(|n| n.id == *id).map(|n| {
                    item(
                        *context,
                        id,
                        n.plain_title(),
                        &n.preview,
                        None,
                        n.tags.clone(),
                    )
                }),
                Context::Bookmarks => bookmarks.iter().find(|b| b.id == *id).map(|b| {
                    item(
                        *context,
                        id,
                        b.title.clone(),
                        &b.excerpt,
                        None,
                        b.tags.clone(),
                    )
                }),
                Context::Books => books
                    .iter()
                    .find(|b| b.id == *id)
                    .map(|b| item(*context, id, b.title.clone(), &b.author, None, Vec::new())),
                Context::Drawings => self
                    .drawings
                    .iter()
                    .find(|d| d.id == *id)
                    .map(|d| item(*context, id, d.name.clone(), "", None, Vec::new())),
            })
            .collect())
    }

    /// Starts a search for what is typed in `field`, with the Commands and the
    /// name matches found. Its Tag Shortcuts narrow the Items to those
    /// carrying all of them; other Shortcuts are not searched for. With no
    /// Title and no Tags, no Items are found, but the recently opened ones
    /// are listed.
    pub fn search(&self, field: &QuickAdd) -> io::Result<Search> {
        let title = field.title();
        let query = title.as_str();
        let mut search = Search {
            query: query.to_owned(),
            context: self.context,
            leading: self.commands(query)?,
            hits: Vec::new(),
            notes: Vec::new(),
            bookmarks: Vec::new(),
        };
        let tags = field.tags();
        let needle = Needle::new(query);
        if needle.is_none() && tags.is_empty() {
            search.leading.extend(self.recent_items()?);
            return Ok(search);
        }
        // Without words, every Item carrying the Tags is a name match.
        let named = |name: &str| needle.as_ref().is_none_or(|n| n.find(name).is_some());
        let tagged = |item: &[String]| tags.iter().all(|t| item.contains(t));
        // Drawings carry no Tags.
        for drawing in self.drawings.iter().filter(|_| tags.is_empty()) {
            if named(&drawing.name) {
                search.hits.push(Hit {
                    row: Row {
                        context: Context::Drawings,
                        id: drawing.id.clone(),
                        title: drawing.name.clone(),
                        snippet: start_of(""),
                        priority: None,
                        tags: Vec::new(),
                    },
                    name_matched: true,
                    changed: drawing.changed.clone(),
                });
            }
        }
        // Books carry no Tags either.
        for book in (self.books.unwrap_or_default().iter()).filter(|_| tags.is_empty()) {
            let by_author = needle.as_ref().and_then(|n| n.find(&book.author));
            let by_name = [&book.title, &book.file_name]
                .into_iter()
                .any(|name| named(name));
            if !by_name && by_author.is_none() {
                continue;
            }
            search.hits.push(Hit {
                row: Row {
                    context: Context::Books,
                    id: book.id.clone(),
                    title: book.title.clone(),
                    snippet: by_author.unwrap_or_else(|| start_of(&book.author)),
                    priority: None,
                    tags: Vec::new(),
                },
                name_matched: true,
                changed: book.changed.clone(),
            });
        }
        let tasks = match &needle {
            Some(_) => self.tasks.search(query)?,
            None => self.tasks.tagged(&tags)?,
        };
        for found in tasks.into_iter().filter(|f| tagged(&f.task.tags)) {
            search.hits.push(Hit {
                changed: found.updated,
                name_matched: found.title_matched || needle.is_none(),
                row: Row {
                    context: Context::Tasks,
                    title: found.task.plain_title(),
                    id: found.task.id,
                    snippet: found.snippet,
                    priority: Some(found.task.priority),
                    tags: found.task.tags,
                },
            });
        }
        for note in (self.notes.list()?.into_iter()).filter(|n| tagged(&n.tags)) {
            let title = note.plain_title(); // what is shown and found
            if !named(&title) {
                search.notes.push(note.id);
                continue;
            }
            search.hits.push(Hit {
                changed: note.updated,
                name_matched: true,
                row: Row {
                    context: Context::Notes,
                    id: note.id,
                    title,
                    snippet: start_of(&note.preview),
                    priority: None,
                    tags: note.tags,
                },
            });
        }
        for bookmark in (self.bookmarks.list()?.into_iter()).filter(|b| tagged(&b.tags)) {
            if !named(&bookmark.title) {
                search.bookmarks.push(bookmark.id);
                continue;
            }
            search.hits.push(Hit {
                changed: bookmark.saved,
                name_matched: true,
                row: Row {
                    context: Context::Bookmarks,
                    id: bookmark.id,
                    title: bookmark.title,
                    snippet: start_of(&bookmark.excerpt),
                    priority: None,
                    tags: bookmark.tags,
                },
            });
        }
        Ok(search)
    }
}

impl Search {
    /// The rows found so far, best first: the Commands (see `commands`), then
    /// Items whose name matched, then those whose text did; in each, Items of
    /// the Context the menu was opened from first, then the most recently
    /// changed. At most `MAX_ROWS` Items. Once the scan is done and nothing
    /// was found for a Title, "New Task '<Title>'", "New Note '<Title>'" and
    /// "New Drawing '<Title>'" are the rows.
    pub fn rows(&self) -> Vec<Entry> {
        let mut order: Vec<&Hit> = self.hits.iter().collect();
        order.sort_by_key(|hit| {
            (
                Reverse(hit.name_matched),
                hit.row.context != self.context,
                Reverse(&hit.changed),
                &hit.row.id,
            )
        });
        let mut rows = self.leading.clone();
        rows.extend((order.into_iter().take(MAX_ROWS)).map(|hit| Entry::Item(hit.row.clone())));
        if rows.is_empty() && self.is_done() && !self.query.is_empty() {
            let q = &self.query;
            rows.extend(
                [
                    (
                        Command::NewTask(q.clone()),
                        format!("New Task '{q}'"),
                        false,
                    ),
                    (
                        Command::NewNote(q.clone()),
                        format!("New Note '{q}'"),
                        false,
                    ),
                    (
                        Command::NewDrawing(q.clone()),
                        format!("New Drawing '{q}'"),
                        false,
                    ),
                ]
                .map(entry),
            );
        }
        rows
    }

    /// Whether every text is scanned: nothing more will be added.
    pub fn is_done(&self) -> bool {
        self.notes.is_empty() && self.bookmarks.is_empty()
    }

    /// Scans the text of up to `items` more Notes and Bookmarks of `menu`
    /// (the one that started this search); `true` while more are left.
    pub fn step(&mut self, menu: &CommandMenu, items: usize) -> bool {
        let take =
            |ids: &mut Vec<String>, left: usize| ids.split_off(ids.len().saturating_sub(left));
        let notes = take(&mut self.notes, items);
        for found in menu.notes.search_ids(&self.query, &notes) {
            let title = found.plain_title();
            self.hits.push(Hit {
                changed: found.updated,
                name_matched: false,
                row: Row {
                    context: Context::Notes,
                    title,
                    id: found.id,
                    snippet: found.snippet,
                    priority: None,
                    tags: found.tags,
                },
            });
        }
        let bookmarks = take(&mut self.bookmarks, items - notes.len());
        for found in menu.bookmarks.search_ids(&self.query, &bookmarks) {
            let bookmark = found.bookmark;
            self.hits.push(Hit {
                changed: bookmark.saved,
                name_matched: false,
                row: Row {
                    context: Context::Bookmarks,
                    id: bookmark.id,
                    title: bookmark.title,
                    snippet: found.snippet,
                    priority: None,
                    tags: bookmark.tags,
                },
            });
        }
        !self.is_done()
    }
}

#[cfg(test)]
mod benchmarks;

#[cfg(test)]
mod tests {
    use super::*;
    use penta_bookmarks::MemoryFiles as BookmarkFiles;
    use penta_notes::MemoryFiles as NoteFiles;
    use penta_tasks::MemoryFiles as TaskFiles;
    use penta_tasks::Now;

    const NOW: Now = Now {
        unix_seconds: 0,
        offset_minutes: 0,
    };
    use std::path::Path;
    use std::sync::Arc;

    /// Real stores on files in memory, filled by hand so that ids and times are known.
    struct Fixture {
        tasks: (Arc<TaskFiles>, Tasks),
        notes: (Arc<NoteFiles>, Notes),
        bookmarks: (Arc<BookmarkFiles>, Bookmarks),
        drawings: Vec<Drawing>,
        books: Option<Vec<Book>>,
        context: Context,
        clipboard: &'static str,
        themes: Vec<Theme>,
        appearance: Appearance,
        recent: Vec<(Context, String)>,
        disk_files: DiskFiles,
    }

    /// What is typed in the field.
    fn typed(text: &str) -> QuickAdd {
        let mut field = QuickAdd::new();
        field.replace(0, 0, text);
        field
    }

    impl Fixture {
        fn new() -> Self {
            let (t, n, b): (Arc<TaskFiles>, Arc<NoteFiles>, Arc<BookmarkFiles>) =
                Default::default();
            Self {
                tasks: (t.clone(), Tasks::open_in(t, Tasks::FOLDER)),
                notes: (n.clone(), Notes::open_in(n, Notes::FOLDER)),
                bookmarks: (b.clone(), Bookmarks::open_in(b, Bookmarks::FOLDER)),
                drawings: Vec::new(),
                books: None,
                context: Context::Tasks,
                clipboard: "",
                themes: ["penta", "dark-sky", "mono"]
                    .map(|id| Theme {
                        id: id.into(),
                        name: id.replace('-', " "),
                    })
                    .into(),
                appearance: Appearance::System,
                recent: Vec::new(),
                disk_files: DiskFiles::default(),
            }
        }

        /// A Task `id` (12 letters), changed at `updated`.
        fn task(&self, id: &str, title: &str, description: &str, updated: &str) {
            let text = format!(
                "---\nid: {id}\ntitle: {title}\npriority: 2\ntags:\n  - work\nupdated: {updated}\n---\n{description}"
            );
            self.tasks
                .0
                .load(Path::new(&format!("Tasks/{id}.md")), text);
        }

        fn note(&self, id: &str, title: &str, body: &str, updated: &str) {
            let text = format!("---\nid: {id}\ntitle: {title}\nupdated: {updated}\n---\n{body}");
            self.notes
                .0
                .load(Path::new(&format!("Notes/{id}.md")), text);
        }

        fn bookmark(&self, id: &str, title: &str, site: &str, address: &str, article: &str) {
            let text = format!(
                "---\nid: {id}\naddress: {address}\ntitle: {title}\nsite: {site}\nsaved: 2024-01-01T00:00:00Z\n---\n{article}"
            );
            let path = format!("Bookmarks/{id}.md");
            self.bookmarks.0.load(Path::new(&path), text);
        }

        fn drawing(&mut self, id: &str, name: &str, changed: &str) {
            self.drawings.push(Drawing {
                id: id.into(),
                name: name.into(),
                changed: changed.into(),
            });
        }

        /// A Book, in a Library that exists from now on.
        fn book(&mut self, id: &str, title: &str, file_name: &str, author: &str, changed: &str) {
            (self.books.get_or_insert_default()).push(Book {
                id: id.into(),
                title: title.into(),
                file_name: file_name.into(),
                author: author.into(),
                changed: changed.into(),
            });
        }

        fn menu(&self) -> CommandMenu<'_> {
            CommandMenu {
                tasks: &self.tasks.1,
                notes: &self.notes.1,
                bookmarks: &self.bookmarks.1,
                drawings: &self.drawings,
                books: self.books.as_deref(),
                context: self.context,
                clipboard: self.clipboard,
                look: Look {
                    themes: &self.themes,
                    theme: "penta",
                    appearance: self.appearance,
                },
                recent: &self.recent,
                disk_files: self.disk_files,
            }
        }

        /// The rows once every text is scanned, as `(context, id)`.
        fn find(&self, query: &str) -> Vec<(Context, String)> {
            rows_of(&self.complete(query).rows())
        }

        fn complete(&self, query: &str) -> Search {
            let menu = self.menu();
            let mut search = menu.search(&typed(query)).unwrap();
            while search.step(&menu, 2) {}
            search
        }
    }

    /// The Items among `rows`, as `(context, id)`.
    fn rows_of(rows: &[Entry]) -> Vec<(Context, String)> {
        rows.iter()
            .filter_map(|row| match row {
                Entry::Item(r) => Some((r.context, r.id.clone())),
                Entry::Command { .. } => None,
            })
            .collect()
    }

    /// The labels of the Commands among `rows`.
    fn labels(rows: &[Entry]) -> Vec<String> {
        rows.iter()
            .filter_map(|row| match row {
                Entry::Command { label, .. } => Some(label.clone()),
                Entry::Item(_) => None,
            })
            .collect()
    }

    fn item(row: &Entry) -> &Row {
        match row {
            Entry::Item(row) => row,
            Entry::Command { .. } => panic!("a Command"),
        }
    }

    fn command(row: &Entry) -> &Command {
        match row {
            Entry::Command { command, .. } => command,
            Entry::Item(_) => panic!("an Item"),
        }
    }

    fn at(context: Context, id: &str) -> (Context, String) {
        (context, id.to_owned())
    }

    const T: Context = Context::Tasks;
    const N: Context = Context::Notes;
    const D: Context = Context::Drawings;
    const B: Context = Context::Bookmarks;
    const L: Context = Context::Books;

    #[test]
    fn name_matches_come_before_text_matches_whatever_the_context_or_age() {
        let mut f = Fixture::new();
        f.context = Context::Notes;
        f.note("aaaaaaaaaaaa", "Other", "about tea", "2024-05-01T00:00:00Z");
        f.task("bbbbbbbbbbbb", "Tea time", "", "2020-01-01T00:00:00Z");
        f.drawing("cccccccccccc", "Tea plan", "2019-01-01T00:00:00Z");
        f.bookmark(
            "dddddddddddd",
            "Other",
            "Site",
            "https://x.test/",
            "some tea",
        );
        assert_eq!(
            f.find("tea"),
            [
                at(T, "bbbbbbbbbbbb"),
                at(D, "cccccccccccc"),
                at(N, "aaaaaaaaaaaa"),
                at(B, "dddddddddddd"),
            ]
        );
    }

    #[test]
    fn within_a_group_the_current_context_comes_first_then_the_most_recently_changed() {
        let mut f = Fixture::new();
        f.note("aaaaaaaaaaaa", "Tea old", "", "2021-01-01T00:00:00Z");
        f.note("bbbbbbbbbbbb", "Tea new", "", "2023-01-01T00:00:00Z");
        f.task("cccccccccccc", "Tea task", "", "2024-01-01T00:00:00Z");
        f.drawing("dddddddddddd", "Tea sketch", "2022-01-01T00:00:00Z");
        let by_recency = [
            at(T, "cccccccccccc"),
            at(N, "bbbbbbbbbbbb"),
            at(D, "dddddddddddd"),
            at(N, "aaaaaaaaaaaa"),
        ];
        f.context = Context::Tasks;
        assert_eq!(f.find("tea"), by_recency);
        f.context = Context::Notes;
        assert_eq!(
            f.find("tea"),
            [
                at(N, "bbbbbbbbbbbb"),
                at(N, "aaaaaaaaaaaa"),
                at(T, "cccccccccccc"),
                at(D, "dddddddddddd"),
            ]
        );
    }

    #[test]
    fn every_searched_field_finds_its_item() {
        let mut f = Fixture::new();
        f.task("aaaaaaaaaaaa", "Plain", "in the description", "");
        f.note("bbbbbbbbbbbb", "Plain", "in the body", "");
        f.bookmark(
            "cccccccccccc",
            "Plain",
            "Sitename",
            "https://addr.test/p",
            "in the article",
        );
        f.drawing("dddddddddddd", "Drawn name", "");
        for (query, expected) in [
            ("description", at(T, "aaaaaaaaaaaa")),
            ("the body", at(N, "bbbbbbbbbbbb")),
            ("sitename", at(B, "cccccccccccc")),
            ("addr.test", at(B, "cccccccccccc")),
            ("the article", at(B, "cccccccccccc")),
            ("drawn", at(D, "dddddddddddd")),
        ] {
            assert_eq!(f.find(query), [expected], "{query}");
        }
    }

    #[test]
    fn a_title_with_a_link_is_shown_and_found_by_its_text() {
        let f = Fixture::new();
        f.task("aaaaaaaaaaaa", "Read [the docs](https://x.test/p)", "", "");
        f.note("bbbbbbbbbbbb", "Visit [the docs](https://x.test/p)", "", "");
        assert_eq!(f.find("x.test"), []);
        assert_eq!(
            f.find("the docs"),
            [at(T, "aaaaaaaaaaaa"), at(N, "bbbbbbbbbbbb")]
        );
        let found = f.complete("the docs");
        let titles: Vec<_> = found.rows().iter().map(|r| item(r).title.clone()).collect();
        assert_eq!(titles, ["Read the docs", "Visit the docs"]);
    }

    #[test]
    fn a_drawing_is_found_by_its_name_only() {
        let mut f = Fixture::new();
        f.drawing("aaaaaaaaaaaa", "Roadmap", "");
        assert!(f.find("arrow").is_empty());
    }

    #[test]
    fn matching_ignores_case_and_accents_and_finds_the_middle_of_a_word() {
        let f = Fixture::new();
        f.note("aaaaaaaaaaaa", "Café Report", "", "");
        for query in ["CAFE", "café", "port", "  fe rep "] {
            assert_eq!(f.find(query), [at(N, "aaaaaaaaaaaa")], "{query}");
        }
    }

    #[test]
    fn a_blank_query_finds_no_items() {
        let f = Fixture::new();
        f.note("aaaaaaaaaaaa", "A", "b", "");
        assert!(f.find("").is_empty());
        assert!(f.find("   ").is_empty());
    }

    #[test]
    fn rows_carry_what_the_list_shows_and_snippets_count_in_utf16_units() {
        let f = Fixture::new();
        f.task("aaaaaaaaaaaa", "Buy", "oat milk 😀 now", "");
        f.note("bbbbbbbbbbbb", "Other", "😀 tea", "");
        let rows = f.complete("milk").rows();
        let row = item(&rows[0]);
        assert_eq!(
            (row.priority, row.tags.as_slice()),
            (Some(2), ["work".to_owned()].as_slice())
        );
        assert_eq!(row.snippet.text, "oat milk 😀 now");
        assert_eq!(row.snippet.matched, 4..8);
        let rows = f.complete("tea").rows();
        let row = item(&rows[0]);
        assert_eq!((row.title.as_str(), row.priority), ("Other", None));
        assert_eq!(row.snippet.text, "😀 tea");
        assert_eq!(row.snippet.matched, 3..6);
    }

    #[test]
    fn text_matches_are_added_as_the_scan_goes_on() {
        let f = Fixture::new();
        f.note("aaaaaaaaaaaa", "Tea", "", "");
        f.note("bbbbbbbbbbbb", "Other", "tea", "");
        f.bookmark("cccccccccccc", "Other", "Site", "https://x.test/", "tea");
        let menu = f.menu();
        let mut search = menu.search(&typed("tea")).unwrap();
        assert_eq!(rows_of(&search.rows()), [at(N, "aaaaaaaaaaaa")]);
        assert!(!search.is_done());
        assert!(search.step(&menu, 1));
        assert_eq!(search.rows().len(), 2);
        assert!(!search.step(&menu, 1));
        assert!(search.is_done());
        assert_eq!(search.rows().len(), 3);
    }

    #[test]
    fn rows_are_capped() {
        let f = Fixture::new();
        for i in 0..MAX_ROWS + 5 {
            let id: String = format!("{i:03}")
                .bytes()
                .map(|d| (b'a' + d - b'0') as char)
                .collect();
            f.note(&format!("{id}aaaaaaaaa"), "Tea", "", "");
        }
        assert_eq!(f.complete("tea").rows().len(), MAX_ROWS);
    }

    fn commands_of(f: &Fixture, query: &str) -> Vec<(Command, String)> {
        (f.complete(query).rows().iter())
            .filter_map(|row| match row {
                Entry::Command { command, label, .. } => Some((command.clone(), label.clone())),
                Entry::Item(_) => None,
            })
            .collect()
    }

    #[test]
    fn commands_whose_name_matches_come_first_at_most_three() {
        let f = Fixture::new();
        f.note("aaaaaaaaaaaa", "New ideas", "", "");
        let rows = f.complete("new").rows();
        assert_eq!(labels(&rows), ["New Task", "New Note", "New Drawing"]);
        assert!(matches!(rows[3], Entry::Item(_)));
        // Four match "o", the first three show.
        assert_eq!(labels(&f.complete("go to").rows()).len(), 3);
        assert_eq!(
            labels(&f.complete("SETT").rows()),
            ["Settings"],
            "case folded, anywhere in the name"
        );
    }

    #[test]
    fn go_to_names_its_context_and_settings_is_one_command() {
        let f = Fixture::new();
        assert_eq!(
            commands_of(&f, "go to n"),
            [(Command::GoTo(N), "Go to Notes".to_owned())]
        );
        assert_eq!(
            commands_of(&f, "settings"),
            [(Command::Settings, "Settings".to_owned())]
        );
    }

    #[test]
    fn creation_commands_found_by_their_name_carry_no_text() {
        let f = Fixture::new();
        assert_eq!(
            commands_of(&f, "new"),
            [
                (Command::NewTask(String::new()), "New Task".to_owned()),
                (Command::NewNote(String::new()), "New Note".to_owned()),
                (Command::NewDrawing(String::new()), "New Drawing".to_owned()),
            ]
        );
    }

    #[test]
    fn priority_shortcuts_are_not_searched_for() {
        let f = Fixture::new();
        f.task("aaaaaaaaaaaa", "Buy milk", "", "");
        assert_eq!(f.find("milk p1 @work"), [at(T, "aaaaaaaaaaaa")]);
    }

    #[test]
    fn nothing_found_offers_to_create_a_task_note_or_drawing_with_the_text() {
        let f = Fixture::new();
        f.note("aaaaaaaaaaaa", "A", "", "");
        assert_eq!(
            commands_of(&f, "Buy milk p1 @home"),
            [
                (
                    Command::NewTask("Buy milk".into()),
                    "New Task 'Buy milk'".to_owned()
                ),
                (
                    Command::NewNote("Buy milk".into()),
                    "New Note 'Buy milk'".to_owned()
                ),
                (
                    Command::NewDrawing("Buy milk".into()),
                    "New Drawing 'Buy milk'".to_owned()
                ),
            ]
        );
        assert!(rows_of(&f.complete("Buy milk").rows()).is_empty());
    }

    #[test]
    fn the_new_task_row_waits_for_the_scan_that_may_find_something() {
        let f = Fixture::new();
        f.note("aaaaaaaaaaaa", "A", "zzz", "");
        let menu = f.menu();
        let mut search = menu.search(&typed("zzz")).unwrap();
        assert!(search.rows().is_empty());
        search.step(&menu, 5);
        assert_eq!(rows_of(&search.rows()), [at(N, "aaaaaaaaaaaa")]);
    }

    #[test]
    fn a_typed_address_is_saved_first() {
        let f = Fixture::new();
        f.note("aaaaaaaaaaaa", "example.com notes", "", "");
        for typed in ["https://Example.com/a?utm_source=x", "example.com/a"] {
            let rows = f.complete(typed).rows();
            assert_eq!(
                command(&rows[0]),
                &Command::SaveBookmark("https://example.com/a".into()),
                "{typed}"
            );
        }
        let rows = f.complete("example.com").rows();
        assert!(matches!(command(&rows[0]), Command::SaveBookmark(_)));
        assert!(matches!(rows[1], Entry::Item(_)));
    }

    #[test]
    fn plain_words_are_no_address() {
        let f = Fixture::new();
        for text in ["milk", "Buy milk.", "a. b", "e.g."] {
            let found = commands_of(&f, text);
            assert!(
                found
                    .iter()
                    .all(|(c, _)| !matches!(c, Command::SaveBookmark(_))),
                "{text}"
            );
        }
    }

    #[test]
    fn a_clipboard_address_is_saved_first_when_saving_is_looked_for() {
        let mut f = Fixture::new();
        f.clipboard = "https://clip.test/page#top";
        let rows = f.complete("s").rows();
        assert_eq!(
            command(&rows[0]),
            &Command::SaveBookmark("https://clip.test/page".into())
        );
        // Not looked for: it stays out.
        let saves = |f: &Fixture, query| {
            (commands_of(f, query).iter()).any(|(c, _)| matches!(c, Command::SaveBookmark(_)))
        };
        assert!(!saves(&f, "notes"));
        // No Address on the clipboard: nothing to Save.
        f.clipboard = "not an address";
        assert!(!saves(&f, "save"));
    }

    #[test]
    fn an_empty_field_offers_the_creation_command_of_the_context() {
        let mut f = Fixture::new();
        for (context, expected) in [
            (Context::Tasks, Command::NewTask(String::new())),
            (Context::Notes, Command::NewNote(String::new())),
            (Context::Drawings, Command::NewDrawing(String::new())),
        ] {
            f.context = context;
            assert_eq!(commands_of(&f, "")[0].0, expected);
        }
        f.context = Context::Bookmarks;
        assert!(commands_of(&f, "").is_empty());
        f.clipboard = "https://clip.test/";
        assert_eq!(
            commands_of(&f, "")[0].0,
            Command::SaveBookmark("https://clip.test/".into())
        );
        // An empty field offers no New Task '<text>' either.
        f.clipboard = "";
        assert!(f.complete("").rows().is_empty());
    }

    /// The Commands among `rows` as `(label, current)`.
    fn marked(f: &Fixture, query: &str) -> Vec<(String, bool)> {
        (f.complete(query).rows().iter())
            .filter_map(|row| match row {
                Entry::Command { label, current, .. } => Some((label.clone(), *current)),
                Entry::Item(_) => None,
            })
            .collect()
    }

    #[test]
    fn a_filter_is_found_by_its_title() {
        let f = Fixture::new();
        let work = f
            .tasks
            .1
            .create_filter("Weekly review", "@work", "", NOW)
            .unwrap();
        assert_eq!(
            commands_of(&f, "REVIEW"),
            [(Command::Filter(work.id), "Weekly review".to_owned())]
        );
    }

    #[test]
    fn a_theme_is_found_by_its_name_and_the_current_one_is_marked() {
        let f = Fixture::new();
        assert_eq!(
            commands_of(&f, "dark sky"),
            [(Command::Theme("dark-sky".into()), "dark sky".to_owned())]
        );
        assert_eq!(marked(&f, "dark sky"), [("dark sky".to_owned(), false)]);
        assert_eq!(marked(&f, "pent"), [("penta".to_owned(), true)]);
    }

    #[test]
    fn appearances_are_found_and_the_current_one_is_marked() {
        let mut f = Fixture::new();
        f.appearance = Appearance::Dark;
        assert_eq!(
            marked(&f, "appearance"),
            [
                ("Appearance: System".to_owned(), false),
                ("Appearance: Light".to_owned(), false),
                ("Appearance: Dark".to_owned(), true),
            ]
        );
        assert_eq!(
            commands_of(&f, "appearance: li")[0].0,
            Command::Appearance(Appearance::Light)
        );
    }

    /// A Note, a Task and a Bookmark carrying `tags`, all about tea.
    fn tagged_fixture() -> Fixture {
        let f = Fixture::new();
        // Tasks carry `work`.
        f.task("aaaaaaaaaaaa", "Tea task", "", "2024-01-01T00:00:00Z");
        for (id, title, tags) in [
            ("bbbbbbbbbbbb", "Tea note", "work\n  - home"),
            ("cccccccccccc", "Tea other", "home"),
        ] {
            let text = format!(
                "---\nid: {id}\ntitle: {title}\ntags:\n  - {tags}\nupdated: 2023-01-01T00:00:00Z\n---\n"
            );
            f.notes.0.load(Path::new(&format!("Notes/{id}.md")), text);
        }
        let text = "---\nid: dddddddddddd\naddress: https://x.test/\ntitle: Tea page\nsite: S\nsaved: 2022-01-01T00:00:00Z\ntags:\n  - work\n---\n";
        f.bookmarks
            .0
            .load(Path::new("Bookmarks/dddddddddddd.md"), text.into());
        f
    }

    #[test]
    fn tags_narrow_the_results_to_items_carrying_all_of_them() {
        let f = tagged_fixture();
        assert_eq!(
            f.find("tea @work"),
            [
                at(T, "aaaaaaaaaaaa"),
                at(N, "bbbbbbbbbbbb"),
                at(B, "dddddddddddd")
            ]
        );
        assert_eq!(f.find("tea @work @home"), [at(N, "bbbbbbbbbbbb")]);
        assert!(f.find("tea @nope").is_empty());
    }

    #[test]
    fn tags_narrow_text_matches_too() {
        let f = tagged_fixture();
        f.note("eeeeeeeeeeee", "Other", "tea in the body", "");
        assert_eq!(f.find("body @work"), []);
        assert_eq!(f.find("body"), [at(N, "eeeeeeeeeeee")]);
    }

    #[test]
    fn only_tags_list_every_item_carrying_them() {
        let mut f = tagged_fixture();
        f.drawing("ffffffffffff", "Drawing", "2025-01-01T00:00:00Z");
        assert_eq!(
            f.find("@work"),
            [
                at(T, "aaaaaaaaaaaa"),
                at(N, "bbbbbbbbbbbb"),
                at(B, "dddddddddddd")
            ]
        );
        assert_eq!(
            f.find("@home"),
            [at(N, "bbbbbbbbbbbb"), at(N, "cccccccccccc")]
        );
    }

    #[test]
    fn an_invalid_tag_word_stays_in_the_text() {
        let f = tagged_fixture();
        f.note("eeeeeeeeeeee", "mail me@work", "", "");
        assert_eq!(f.find("me@work"), [at(N, "eeeeeeeeeeee")]);
    }

    #[test]
    fn an_empty_field_lists_the_recently_opened_items_after_the_creation_command() {
        let mut f = tagged_fixture();
        f.drawing("ffffffffffff", "Sketch", "");
        f.recent = vec![
            at(B, "dddddddddddd"),
            at(N, "gone00000000"),
            at(T, "aaaaaaaaaaaa"),
            at(D, "ffffffffffff"),
            at(N, "cccccccccccc"),
        ];
        let rows = f.complete("").rows();
        assert_eq!(labels(&rows), ["New Task"]);
        assert_eq!(
            rows_of(&rows),
            [
                at(B, "dddddddddddd"),
                at(T, "aaaaaaaaaaaa"),
                at(D, "ffffffffffff"),
                at(N, "cccccccccccc")
            ]
        );
        assert_eq!(item(&rows[2]).title, "Tea task");
        assert_eq!(item(&rows[2]).priority, Some(2));
        // Typing replaces them.
        assert!(rows_of(&f.complete("sketch").rows()) == [at(D, "ffffffffffff")]);
    }

    #[test]
    fn a_book_is_found_by_title_file_name_or_author_but_by_no_text() {
        let mut f = Fixture::new();
        f.book("aaaaaaaaaaaa", "Walden", "x.epub", "Thoreau", "");
        f.book("bbbbbbbbbbbb", "Other", "Thoreau-notes.pdf", "", "");
        f.book("cccccccccccc", "Café", "c.pdf", "Henry D. Thoreau", "");
        assert_eq!(f.find("walden"), [at(L, "aaaaaaaaaaaa")]);
        assert_eq!(
            f.find("thoreau"),
            [
                at(L, "aaaaaaaaaaaa"),
                at(L, "bbbbbbbbbbbb"),
                at(L, "cccccccccccc")
            ]
        );
        assert_eq!(f.find("cafe"), [at(L, "cccccccccccc")]);
        let rows = f.complete("henry").rows();
        let book = item(&rows[0]);
        assert_eq!(
            (book.title.as_str(), book.snippet.text.as_str()),
            ("Café", "Henry D. Thoreau")
        );
        assert_eq!(book.snippet.matched, 0..5, "the match is shown");
        assert_eq!(
            item(&f.complete("walden").rows()[0]).snippet.text,
            "Thoreau"
        );
    }

    #[test]
    fn books_rank_with_the_other_items_and_tags_leave_them_out() {
        let mut f = tagged_fixture();
        f.context = Context::Books;
        f.book("eeeeeeeeeeee", "Tea book", "", "", "2020-01-01T00:00:00Z");
        f.drawing("ffffffffffff", "Tea sketch", "2030-01-01T00:00:00Z");
        assert_eq!(f.find("tea")[0], at(L, "eeeeeeeeeeee"));
        assert!(!f.find("@work").contains(&at(L, "eeeeeeeeeeee")));
    }

    #[test]
    fn the_book_commands_exist_only_with_a_library() {
        let mut f = Fixture::new();
        let none = |f: &Fixture, q: &str| {
            let found = commands_of(f, q);
            !found
                .iter()
                .any(|(c, _)| matches!(c, Command::ImportBook | Command::GoTo(L)))
        };
        assert!(none(&f, "import") && none(&f, "go to books"));
        f.books = Some(Vec::new());
        assert_eq!(
            commands_of(&f, "import book"),
            [(Command::ImportBook, "Import Book".to_owned())]
        );
        assert_eq!(
            commands_of(&f, "go to books"),
            [(Command::GoTo(L), "Go to Books".to_owned())]
        );
    }

    #[test]
    fn an_empty_field_in_books_offers_import_and_lists_recent_books() {
        let mut f = Fixture::new();
        f.context = Context::Books;
        f.book("aaaaaaaaaaaa", "Walden", "", "Thoreau", "");
        f.recent = vec![at(L, "gone00000000"), at(L, "aaaaaaaaaaaa")];
        let rows = f.complete("").rows();
        assert_eq!(labels(&rows), ["Import Book"]);
        assert_eq!(rows_of(&rows), [at(L, "aaaaaaaaaaaa")]);
    }

    #[test]
    fn the_disk_file_commands_are_offered_where_they_work() {
        let offered = |can_keep, drawing_open| {
            let mut f = Fixture::new();
            f.disk_files = DiskFiles {
                can_keep,
                drawing_open,
            };
            // Each is found by its name; "…" is not typed.
            ["Open", "Import", "Save As", "Save a Copy"]
                .into_iter()
                .filter_map(|name| {
                    (commands_of(&f, name).into_iter())
                        .find(|(_, label)| label.starts_with(name) && label.ends_with('…'))
                })
                .map(|(command, _)| command)
                .collect::<Vec<_>>()
        };
        use Command::*;
        assert_eq!(offered(true, false), [OpenFile, ImportFile]);
        assert_eq!(
            offered(true, true),
            [OpenFile, ImportFile, SaveAs, SaveACopy]
        );
        assert_eq!(offered(false, false), [ImportFile]);
        assert_eq!(offered(false, true), [ImportFile, SaveACopy]);
    }

    #[test]
    fn a_disk_file_command_is_found_by_name_and_has_its_label() {
        let mut f = Fixture::new();
        f.disk_files.drawing_open = true;
        f.disk_files.can_keep = true;
        assert_eq!(
            commands_of(&f, "save as"),
            [(Command::SaveAs, "Save As…".to_owned())]
        );
    }
}
