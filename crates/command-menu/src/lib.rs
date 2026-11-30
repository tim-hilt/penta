//! The Command Menu: one query finds Items across the Contexts, ranked.
//!
//! Names (Titles, Drawing names) match at once; text matches follow as the
//! scan of the files goes on in slices (`Search::step`), so that a client can
//! yield to input between them and drop a `Search` the next keystroke makes
//! stale. Matching is `pkm-search`'s. Owns every rule; clients draw the rows.

use pkm_bookmarks::Bookmarks;
use pkm_notes::Notes;
use pkm_search::{Needle, Snippet, start_of};
use pkm_tasks::Tasks;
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
}

/// A Drawing as the client knows it: Drawings are not read here, only named.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Drawing {
    pub id: String,
    pub name: String,
    /// When it last changed, as UTC ISO 8601; empty if unknown.
    pub changed: String,
}

/// What the Command Menu searches, as the client opened it.
pub struct CommandMenu<'a> {
    pub tasks: &'a Tasks,
    pub notes: &'a Notes,
    pub bookmarks: &'a Bookmarks,
    pub drawings: &'a [Drawing],
    /// Where the Command Menu was opened from: its Items rank first.
    pub context: Context,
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
    hits: Vec<Hit>,
    /// The Notes and Bookmarks whose text is still to scan.
    notes: Vec<String>,
    bookmarks: Vec<String>,
}

impl CommandMenu<'_> {
    /// Starts a search for `query`, with the name matches found. A blank
    /// query finds nothing.
    pub fn search(&self, query: &str) -> io::Result<Search> {
        let mut search = Search {
            query: query.to_owned(),
            context: self.context,
            hits: Vec::new(),
            notes: Vec::new(),
            bookmarks: Vec::new(),
        };
        let Some(needle) = Needle::new(query) else {
            return Ok(search);
        };
        for drawing in self.drawings {
            if needle.find(&drawing.name).is_some() {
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
        for found in self.tasks.search(query)? {
            search.hits.push(Hit {
                changed: found.updated,
                name_matched: found.title_matched,
                row: Row {
                    context: Context::Tasks,
                    id: found.task.id,
                    title: found.task.title,
                    snippet: found.snippet,
                    priority: Some(found.task.priority),
                    tags: found.task.tags,
                },
            });
        }
        for note in self.notes.list()? {
            if needle.find(&note.title).is_none() {
                search.notes.push(note.id);
                continue;
            }
            search.hits.push(Hit {
                changed: note.updated,
                name_matched: true,
                row: Row {
                    context: Context::Notes,
                    id: note.id,
                    title: note.title,
                    snippet: start_of(&note.preview),
                    priority: None,
                    tags: note.tags,
                },
            });
        }
        for bookmark in self.bookmarks.list()? {
            if needle.find(&bookmark.title).is_none() {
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
    /// The rows found so far, best first: name matches, then text matches;
    /// in each, Items of the Context the menu was opened from first, then the
    /// most recently changed. At most `MAX_ROWS`.
    pub fn rows(&self) -> Vec<Row> {
        let mut order: Vec<&Hit> = self.hits.iter().collect();
        order.sort_by_key(|hit| {
            (
                Reverse(hit.name_matched),
                hit.row.context != self.context,
                Reverse(&hit.changed),
                &hit.row.id,
            )
        });
        (order.into_iter().take(MAX_ROWS))
            .map(|hit| hit.row.clone())
            .collect()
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
            self.hits.push(Hit {
                changed: found.updated,
                name_matched: false,
                row: Row {
                    context: Context::Notes,
                    id: found.id,
                    title: found.title,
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
mod tests {
    use super::*;
    use pkm_bookmarks::MemoryFiles as BookmarkFiles;
    use pkm_notes::MemoryFiles as NoteFiles;
    use pkm_tasks::MemoryFiles as TaskFiles;
    use std::path::Path;
    use std::sync::Arc;

    /// Real stores on files in memory, filled by hand so that ids and times are known.
    struct Fixture {
        tasks: (Arc<TaskFiles>, Tasks),
        notes: (Arc<NoteFiles>, Notes),
        bookmarks: (Arc<BookmarkFiles>, Bookmarks),
        drawings: Vec<Drawing>,
        context: Context,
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
                context: Context::Tasks,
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

        fn menu(&self) -> CommandMenu<'_> {
            CommandMenu {
                tasks: &self.tasks.1,
                notes: &self.notes.1,
                bookmarks: &self.bookmarks.1,
                drawings: &self.drawings,
                context: self.context,
            }
        }

        /// The rows once every text is scanned, as `(context, id)`.
        fn find(&self, query: &str) -> Vec<(Context, String)> {
            rows_of(&self.complete(query).rows())
        }

        fn complete(&self, query: &str) -> Search {
            let menu = self.menu();
            let mut search = menu.search(query).unwrap();
            while search.step(&menu, 2) {}
            search
        }
    }

    fn rows_of(rows: &[Row]) -> Vec<(Context, String)> {
        rows.iter().map(|r| (r.context, r.id.clone())).collect()
    }

    fn at(context: Context, id: &str) -> (Context, String) {
        (context, id.to_owned())
    }

    const T: Context = Context::Tasks;
    const N: Context = Context::Notes;
    const D: Context = Context::Drawings;
    const B: Context = Context::Bookmarks;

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
    fn a_blank_query_finds_nothing() {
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
        assert_eq!(
            (rows[0].priority, rows[0].tags.as_slice()),
            (Some(2), ["work".to_owned()].as_slice())
        );
        assert_eq!(rows[0].snippet.text, "oat milk 😀 now");
        assert_eq!(rows[0].snippet.matched, 4..8);
        let rows = f.complete("tea").rows();
        assert_eq!((rows[0].title.as_str(), rows[0].priority), ("Other", None));
        assert_eq!(rows[0].snippet.text, "😀 tea");
        assert_eq!(rows[0].snippet.matched, 3..6);
    }

    #[test]
    fn text_matches_are_added_as_the_scan_goes_on() {
        let f = Fixture::new();
        f.note("aaaaaaaaaaaa", "Tea", "", "");
        f.note("bbbbbbbbbbbb", "Other", "tea", "");
        f.bookmark("cccccccccccc", "Other", "Site", "https://x.test/", "tea");
        let menu = f.menu();
        let mut search = menu.search("tea").unwrap();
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
}
