//! The Library: the Books a user has imported.
//!
//! Layout: see `store`. Files sit in the Books folder under their own names,
//! the state of each Book hidden beside them, found by file name, else by
//! SHA-256. A Book's ID is its Item ID, random at Import. Imports are staged
//! and renamed into place, so a Book is either fully there or not at all.
//!
//! The Books are found when the Library is opened and by each listing
//! (`books`), and kept in memory: Imports, Deletes and edits change that and
//! the files together.
//!
//! A `DetailsPass` reads in the background the details Books lack, one Book
//! at a time, telling the Gallery when to list again.

use crate::book_cache::BookCache;
pub use crate::details::format_of;
use crate::details::{self, Details, Format, Size};
use crate::epub::{self, Epub};
use crate::files::{self, flush_ordered, ignore_not_found, unique_name, write_atomically};
use crate::fraction;
use crate::listing::{Listing, Sort, SortKey, progress_changes_gallery};
use crate::markup::{Anchor, Highlight, Markup, PageComment, Rgb};
use crate::progress::{Place, ReadingProgress};
use crate::state::{self, BookState};
use crate::store::Folder;
use penta_base::highlight_colors::{HighlightColor, HighlightColors, Preferences};
use penta_base::item_id::ItemId;
use penta_base::sha256::Sha256;
use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant, SystemTime};

/// The fewest Books `books` lists on a thread of their own.
const MIN_PER_THREAD: usize = 32;

/// A Book in the Library.
#[derive(Debug, Clone, PartialEq)]
pub struct Book {
    /// The Item ID.
    pub id: String,
    /// The stored File.
    pub path: PathBuf,
    /// The SHA-256 of the File, lowercase hex: what is made from its content,
    /// e.g. a Cover, is the same for the same value.
    pub sha256: String,
    /// Date Imported, in milliseconds since the Unix epoch.
    pub imported: u64,
    /// Where the user left off; none if the Book was never opened, or its
    /// state is missing or unreadable.
    pub progress: Option<ReadingProgress>,
    /// What was read from the File: at Import, or by `read_details` for a PDF
    /// read later. None until then, or if they are unreadable.
    pub details: Option<Details>,
}

impl Book {
    /// An EPUB once its details are read, else a PDF.
    pub fn format(&self) -> Format {
        self.details.as_ref().map_or(Format::Pdf, Details::format)
    }

    /// The Title: the title stored in the File, or else its name without
    /// extension.
    pub fn title(&self) -> String {
        self.details
            .as_ref()
            .and_then(|d| d.title.clone())
            .unwrap_or_else(|| {
                let stem = self.path.file_stem().unwrap_or_default();
                stem.to_string_lossy().into_owned()
            })
    }

    /// How far the user has got, in whole percent rounded down. For a PDF it
    /// counts the page they are on: 100 only on the last page. For an EPUB it
    /// counts the characters before their place: 100 only at the end. None if
    /// the Book was never opened, its size isn't known yet, or the Reading
    /// Progress is of another Format.
    pub fn percent_read(&self) -> Option<u8> {
        let (reached, total) = match (&self.details.as_ref()?.size, self.progress?.place) {
            (Size::Pages(pages), Place::Pdf { page_index, .. }) => {
                (u64::from(page_index) + 1, u64::from(*pages))
            }
            (
                Size::Characters(items),
                Place::Epub {
                    spine_index,
                    offset,
                },
            ) => (
                fraction::characters_before(items, spine_index, offset),
                items.iter().sum(),
            ),
            _ => return None,
        };
        (total > 0).then(|| (100 * u128::from(reached) / u128::from(total)).min(100) as u8)
    }
}

/// Why an Import failed.
#[derive(Debug)]
pub enum ImportError {
    /// Reading or copying the File failed. Nothing was imported.
    Io(io::Error),
    /// The File is an EPUB the app can't read. Nothing was imported.
    Epub(epub::Error),
    /// The File is neither a PDF nor an EPUB. Nothing was imported.
    UnsupportedFormat,
    /// The PDF can't be opened. Nothing was imported.
    UnreadablePdf,
    /// The PDF needs a password to open. Nothing was imported.
    LockedPdf,
}

impl From<io::Error> for ImportError {
    fn from(e: io::Error) -> Self {
        Self::Io(e)
    }
}

impl From<epub::Error> for ImportError {
    fn from(e: epub::Error) -> Self {
        Self::Epub(e)
    }
}

impl std::fmt::Display for ImportError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(e) => e.fmt(f),
            Self::Epub(e) => e.fmt(f),
            Self::UnsupportedFormat => f.write_str("not a PDF or EPUB"),
            Self::UnreadablePdf => PdfProblem::Unreadable.fmt(f),
            Self::LockedPdf => PdfProblem::Locked.fmt(f),
        }
    }
}

impl std::error::Error for ImportError {}

/// Why a `PdfReader` refuses a PDF.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PdfProblem {
    /// It can't be opened, e.g. because it is damaged.
    Unreadable,
    /// It needs a password to open. PDFs that only restrict permissions aren't locked.
    Locked,
}

impl std::fmt::Display for PdfProblem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Unreadable => "the PDF can't be opened",
            Self::Locked => "the PDF is password-protected",
        })
    }
}

impl From<PdfProblem> for ImportError {
    fn from(problem: PdfProblem) -> Self {
        match problem {
            PdfProblem::Unreadable => Self::UnreadablePdf,
            PdfProblem::Locked => Self::LockedPdf,
        }
    }
}

/// Reads what a PDF says about itself: the client's PDF engine does, as the
/// core never parses PDFs (ADR-0003). The core calls it with the path of the
/// File, before the File is copied and when a Book lacks its details, from
/// the thread of the Import or of the details pass, not the main thread.
pub trait PdfReader: Send + Sync {
    /// The details of the PDF at `path`, with `Size::Pages`; or why it is refused.
    fn read(&self, path: &Path) -> Result<Details, PdfProblem>;
}

/// Told what the details pass did, from its thread, not the main thread.
pub trait GalleryObserver: Send + Sync {
    /// The pass read details: the Gallery should list the Library again.
    fn gallery_changed(&self);
}

/// The fewest details one pass reads between two calls to `GalleryObserver`,
/// so a burst of reads tells the Gallery once, not once per PDF.
const BATCH: usize = 16;
/// The longest a pass reads without telling the Gallery, so the first reads
/// show while a slow read holds up the rest of the batch.
const BATCH_SPAN: Duration = Duration::from_millis(500);

/// The background pass that reads missing details, started by
/// `DetailsPass::start`. Dropping it stops the pass once the Book it is
/// reading is done.
pub struct DetailsPass {
    cancelled: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl DetailsPass {
    /// Starts the pass on a background thread: it finds the Books in the
    /// folder again, so it sees those Sync brought, then reads the details the
    /// Library lacks, one Book at a time (PDFs with `reader`), and tells
    /// `observer` when the Gallery should list again — coalesced, so a burst
    /// of reads lists once. A File that can't be read, e.g. a PDF `reader`
    /// refuses, is skipped, and a later pass tries it again. Details stay on
    /// this Device.
    pub fn start(
        library: Arc<Library>,
        reader: Arc<dyn PdfReader>,
        observer: Arc<dyn GalleryObserver>,
    ) -> Self {
        let cancelled = Arc::new(AtomicBool::new(false));
        let thread = thread::Builder::new()
            .name("details".into())
            .spawn({
                let cancelled = cancelled.clone();
                move || {
                    // Below the UI's priority, as work the user didn't ask for.
                    #[cfg(target_vendor = "apple")]
                    unsafe {
                        libc::pthread_set_qos_class_self_np(
                            libc::qos_class_t::QOS_CLASS_UTILITY,
                            0,
                        );
                    }
                    run_pass(&library, reader.as_ref(), observer.as_ref(), &cancelled)
                }
            })
            .expect("spawn the details pass");
        Self {
            cancelled,
            thread: Some(thread),
        }
    }
}

impl Drop for DetailsPass {
    /// Stops the thread, waiting for the Book it may be reading.
    fn drop(&mut self) {
        self.cancelled.store(true, Relaxed);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// One pass: reads the Books without details, newest Import first, and tells
/// `observer` when the Gallery should list again — at most once per `BATCH`
/// details read or `BATCH_SPAN` elapsed, and once more after the last read.
/// The Gallery lists every Book again, so not one Book at a time.
fn run_pass(
    library: &Library,
    reader: &dyn PdfReader,
    observer: &dyn GalleryObserver,
    cancelled: &AtomicBool,
) {
    // Sync may have brought Books since the last listing.
    let _ = library.refresh();
    let mut read = 0;
    let mut told = Instant::now();
    for id in library.books_lacking_details() {
        if cancelled.load(Relaxed) {
            break;
        }
        if library.read_details(&id, reader).unwrap_or(false) {
            read += 1;
            if read >= BATCH || told.elapsed() >= BATCH_SPAN {
                observer.gallery_changed();
                read = 0;
                told = Instant::now();
            }
        }
    }
    if read > 0 {
        observer.gallery_changed();
    }
}

/// What an Import did.
#[derive(Debug, Clone, PartialEq)]
pub enum ImportResult {
    /// The File was copied into the Library as a new Book.
    Imported(Book),
    /// The Library already held a File with the same content, possibly under
    /// another name. Nothing was copied; this is the existing Book.
    AlreadyImported(Book),
}

/// The Library: the Books folder, with its Books kept in memory.
#[derive(Debug)]
pub struct Library {
    folder: Folder,
    /// The state of each Book, by Item ID. Found by `refresh` and changed by
    /// Imports, Deletes and edits, which write the files under this lock, so
    /// they never interleave.
    books: Mutex<HashMap<String, BookState>>,
    /// Held while details or the Preferences are read, changed and written, so
    /// concurrent edits never overwrite each other. Taken before `books`, if
    /// both are.
    writing: Mutex<()>,
    /// The details of each Book read so far, by ID, see `details_of`. Changed
    /// under `writing` by `set_details`, the only writer of the files.
    details: BookCache<Details>,
}

impl Library {
    /// Opens the Library in the Books folder `root`, creating it if needed and
    /// discarding leftovers of Imports that never finished. Files in it that
    /// are Books but have no state yet get one: see `Folder::scan`.
    pub fn open(root: impl Into<PathBuf>) -> io::Result<Self> {
        let folder = Folder::open(root)?;
        let books = index(folder.scan()?);
        let library = Library {
            folder,
            books: Mutex::new(books),
            writing: Mutex::new(()),
            details: BookCache::new(),
        };
        library.migrate_legacy_preferences()?;
        Ok(library)
    }

    /// Finds the Books in the folder again, so Files added, renamed or deleted
    /// outside the app, and states changed by Sync, are seen.
    fn refresh(&self) -> io::Result<()> {
        self.migrate_legacy_preferences()?;
        self.rescan(&mut self.catalog())
    }

    /// Replaces `books` with the Books the folder holds now (`Folder::scan`),
    /// forgetting the details of those whose File changed.
    fn rescan(&self, books: &mut HashMap<String, BookState>) -> io::Result<()> {
        let found = index(self.folder.scan()?);
        for (id, state) in &found {
            if books.get(id).is_some_and(|old| old.sha256 != state.sha256) {
                self.details.forget(id);
            }
        }
        *books = found;
        Ok(())
    }

    /// Copies the File at `source` into the Library, unchanged and under its
    /// own name, or with " 2", " 3"... if that is taken. Importing a File that
    /// is already there copies nothing and returns its Book as
    /// `AlreadyImported`.
    ///
    /// A File that is neither a PDF nor an EPUB (see [`format_of`]) is
    /// rejected before anything is copied. So is an EPUB that isn't a valid
    /// reflowable one without DRM, and a PDF that `reader` refuses. The details
    /// of a PDF are read by `reader`, those of an EPUB by the core, and kept.
    ///
    /// `progress(copied, total)` is called with the bytes processed so far out
    /// of the File's size: first with 0, last with the total.
    pub fn import(
        &self,
        source: &Path,
        reader: &dyn PdfReader,
        progress: impl FnMut(u64, u64),
    ) -> Result<ImportResult, ImportError> {
        let name = source
            .file_name()
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "source has no file name"))?
            .to_string_lossy()
            .into_owned();
        let format = format_of(source)?.ok_or(ImportError::UnsupportedFormat)?;
        // Read before anything is copied, so a File that is refused leaves nothing behind.
        let details = match format {
            Format::Pdf => reader.read(source)?,
            Format::Epub => read_epub_details(source)?,
        };

        let staged = self.folder.staging().join(unique_name());
        let result = self.import_staged(source, &staged, &name, progress);
        // Nothing left to remove after a successful rename.
        let _ = fs::remove_file(&staged);

        let (id, is_new) = result?;
        self.set_details(&id, &details)?;
        let book = self
            .book(&id)?
            .ok_or_else(|| io::Error::other("imported Book is empty"))?;
        Ok(if is_new {
            ImportResult::Imported(book)
        } else {
            ImportResult::AlreadyImported(book)
        })
    }

    /// Copies `source` into the `staged` file and moves it into the Library as
    /// a Book called `name`, unless the Library has the File already. Returns
    /// the Book's ID, and whether it is new.
    fn import_staged(
        &self,
        source: &Path,
        staged: &Path,
        name: &str,
        progress: impl FnMut(u64, u64),
    ) -> io::Result<(String, bool)> {
        let sha256 = copy_hashed(source, staged, progress)?;
        let mut books = self.catalog();
        // Outside changes first, so a File added there is not imported twice.
        self.rescan(&mut books)?;
        // A duplicate keeps the name it was first imported under.
        if let Some(book) = books.values().find(|book| book.sha256 == sha256) {
            return Ok((book.id.clone(), false));
        }
        let mut id = state::new_id();
        while books.contains_key(&id) {
            id = state::new_id();
        }
        let book = BookState {
            id,
            file_name: self.folder.free_name(name),
            sha256,
            imported: now(),
            markup: Markup::default(),
            progress: None,
            changes: Default::default(),
        };
        fs::rename(staged, self.folder.file(&book.file_name))?;
        self.folder.write_state(&book)?;
        let id = book.id.clone();
        books.insert(id.clone(), book);
        Ok((id, true))
    }

    /// All Books, newest Import first. Sees what changed in the folder
    /// outside the app.
    pub fn books(&self) -> io::Result<Vec<Book>> {
        self.refresh()?;
        let mut books = self.books_without_details();
        // Reading each Book's details dominates, so a large Library is spread
        // over the cores: 1,000 Books list in half the time. A small one lists
        // on this thread.
        let threads = std::thread::available_parallelism().map_or(1, usize::from);
        let per_thread = chunk_size(books.len(), threads);
        let read = |chunk: &mut [Book]| {
            for book in chunk {
                book.details = self.details_of(&book.id);
            }
        };
        if books.len() <= per_thread {
            read(&mut books);
        } else {
            std::thread::scope(|scope| {
                for chunk in books.chunks_mut(per_thread) {
                    scope.spawn(move || read(chunk));
                }
            });
        }
        Ok(books)
    }

    /// The Books, newest Import first, and their `Listing` in the order of
    /// `sort`: `order` gives positions in the Books. One call lists both,
    /// so a client holding both sees the same Books.
    pub fn listing(&self, sort: Sort) -> io::Result<(Vec<Book>, Listing)> {
        let books = self.books()?;
        let listing = Listing::new(&books, sort);
        Ok((books, listing))
    }

    /// The Books as they are known, newest Import first, without their details.
    fn books_without_details(&self) -> Vec<Book> {
        let mut books: Vec<Book> = self
            .catalog()
            .values()
            .map(|state| self.book_of(state, None))
            .collect();
        books.sort_by(|a, b| b.imported.cmp(&a.imported).then_with(|| a.id.cmp(&b.id)));
        books
    }

    /// Book `id`, as `books` lists it; none if it isn't in the Library. An `id`
    /// that isn't an Item ID is `InvalidInput`.
    pub fn book(&self, id: &str) -> io::Result<Option<Book>> {
        check_id(id)?;
        let book = self
            .catalog()
            .get(id)
            .map(|state| self.book_of(state, None));
        Ok(book.map(|book| Book {
            details: self.details_of(id),
            ..book
        }))
    }

    /// EPUB `id`, opened for reading, with the character counts stored at Import
    /// so that they need no scan; none for a PDF, a Book that isn't in the
    /// Library, or an EPUB that can't be opened anymore. An `id` that isn't an
    /// Item ID is `InvalidInput`.
    pub fn open_epub(&self, id: &str) -> io::Result<Option<Epub>> {
        let Some(book) = self.book(id)? else {
            return Ok(None);
        };
        if book.format() != Format::Epub {
            return Ok(None);
        }
        // Empty, hence ignored by `with_characters`, for a Book without them.
        let stored = match book.details {
            Some(Details {
                size: Size::Characters(items),
                ..
            }) => items,
            _ => Vec::new(),
        };
        Ok(Epub::open(&book.path)
            .ok()
            .map(|epub| epub.with_characters(stored)))
    }

    /// The bytes of the Cover image of EPUB `id`; none for a PDF, a Book that
    /// isn't in the Library, or an EPUB without images. An `id` that isn't an
    /// Item ID is `InvalidInput`.
    pub fn epub_cover(&self, id: &str) -> io::Result<Option<Vec<u8>>> {
        Ok(self.open_epub(id)?.and_then(|epub| epub.cover()))
    }

    /// The IDs of the Books without details, newest Import first: those the
    /// details pass reads. A Book gets details at Import; it lacks them if its
    /// File arrived otherwise (put in the folder, Synced) or was edited since.
    pub(crate) fn books_lacking_details(&self) -> Vec<String> {
        self.books_without_details()
            .into_iter()
            .filter(|book| self.details_of(&book.id).is_none())
            .map(|book| book.id)
            .collect()
    }

    /// Reads the details of Book `id`, if it has none, and keeps them: a PDF's
    /// with `reader`, an EPUB's in the core. A File that can't be read keeps
    /// none. Returns whether they were kept. An `id` that isn't an Item ID is
    /// `InvalidInput`.
    pub(crate) fn read_details(&self, id: &str, reader: &dyn PdfReader) -> io::Result<bool> {
        check_id(id)?;
        let book = self
            .catalog()
            .get(id)
            .map(|state| self.book_of(state, None));
        let Some(book) = book.filter(|book| self.details_of(&book.id).is_none()) else {
            return Ok(false);
        };
        let details = match format_of(&book.path) {
            Ok(Some(Format::Pdf)) => reader.read(&book.path).ok(),
            Ok(Some(Format::Epub)) => read_epub_details(&book.path).ok(),
            _ => None,
        };
        let Some(details) = details else {
            return Ok(false);
        };
        self.set_details(id, &details)?;
        Ok(true)
    }

    /// Keeps `details`, read from the File of Book `id`, on this Device,
    /// replacing any before; `Book::details` returns them as `details` stores
    /// them. Does nothing for a Book that isn't in the Library. An `id` that
    /// isn't an Item ID is `InvalidInput`.
    fn set_details(&self, id: &str, details: &Details) -> io::Result<()> {
        check_id(id)?;
        let bytes = details::encode(details);
        // Under `writing`, so the cache ends as the last write left the file,
        // and a Delete in between leaves no details behind.
        let _writing = self.writing();
        if !self.catalog().contains_key(id) {
            return Ok(());
        }
        write_atomically(&self.folder.staging(), &self.folder.details(id), &bytes)?;
        // As stored, i.e. normalized.
        self.details.set(id, details::decode(&bytes));
        Ok(())
    }

    /// The details of Book `id`. Read once, then kept in memory.
    fn details_of(&self, id: &str) -> Option<Details> {
        self.details.get_or_read(id, || {
            fs::read(self.folder.details(id))
                .ok()
                .and_then(|bytes| details::decode(&bytes))
        })
    }

    /// The Book of `state`, with `details`.
    fn book_of(&self, state: &BookState, details: Option<Details>) -> Book {
        Book {
            id: state.id.clone(),
            path: self.folder.file(&state.file_name),
            sha256: state.sha256.clone(),
            imported: state.imported,
            progress: state.progress,
            details,
        }
    }

    /// Stores `progress` as the Reading Progress of Book `id`, replacing the
    /// previous one, without a trace, and says whether that changes what the
    /// Gallery for `sort` shows: see `listing::progress_changes_gallery`.
    /// Saving for a Book that isn't in the Library (never imported, or
    /// Deleted, even just now) does nothing and says no change. An `id` that
    /// isn't an Item ID is `InvalidInput`.
    pub fn save_progress(
        &self,
        id: &str,
        progress: &ReadingProgress,
        sort: Sort,
    ) -> io::Result<bool> {
        check_id(id)?;
        let mut books = self.catalog();
        let Some(state) = self.take_in_synced(&mut books, id) else {
            return Ok(false);
        };
        let before = self.book_of(state, self.details_of(id));
        let after = Book {
            progress: Some(*progress),
            ..before.clone()
        };
        let last_reads = match sort.key {
            SortKey::RecentlyRead => books
                .values()
                .filter(|other| other.id != id)
                .filter_map(|other| other.progress)
                .map(|p| p.last_read)
                .collect(),
            _ => Vec::new(),
        };
        let changes = progress_changes_gallery(sort, &before, &after, last_reads);
        self.store(&mut books, id, |state| state.progress = Some(*progress))?;
        Ok(changes)
    }

    /// The Markup of Book `id`, oldest first: empty if it has none, or the
    /// Book isn't in the Library. An `id` that isn't an Item ID is
    /// `InvalidInput`.
    pub fn markup(&self, id: &str) -> io::Result<Markup> {
        check_id(id)?;
        Ok(self
            .catalog()
            .get(id)
            .map(|state| state.markup.listed())
            .unwrap_or_default())
    }

    /// Adds a Highlight of `quoted_text` at `anchor` in `color`, `created` in
    /// milliseconds since the Unix epoch, to Book `id`, and returns it. It is
    /// independent of any Highlight already there, also on the same text. For
    /// a Book that isn't in the Library it adds nothing and returns `None`. A
    /// corrupt state is replaced.
    pub fn add_highlight(
        &self,
        id: &str,
        anchor: Anchor,
        quoted_text: &str,
        color: Rgb,
        created: u64,
    ) -> io::Result<Option<Highlight>> {
        let highlight = Highlight {
            id: state::new_id(),
            anchor,
            quoted_text: quoted_text.to_owned(),
            color,
            created,
            comment: None,
        };
        let added = self.edit_state(id, |state| state.markup.highlights.push(highlight.clone()))?;
        Ok(added.then_some(highlight))
    }

    /// Sets the color of Highlight `highlight` of Book `id`. Does nothing for a
    /// Highlight that isn't there, or a Book that isn't in the Library.
    pub fn set_highlight_color(&self, id: &str, highlight: &str, color: Rgb) -> io::Result<()> {
        self.edit_state(id, |s| s.set_highlight_color(highlight, color, now()))
            .map(drop)
    }

    /// Sets the Comment of Highlight `highlight` of Book `id` to `comment`.
    /// Empty `comment` deletes the Comment. Does nothing for a Highlight that
    /// isn't there, or a Book that isn't in the Library.
    pub fn set_highlight_comment(
        &self,
        id: &str,
        highlight: &str,
        comment: &str,
    ) -> io::Result<()> {
        self.edit_state(id, |s| s.set_highlight_comment(highlight, comment, now()))
            .map(drop)
    }

    /// Removes Highlight `highlight` from Book `id`, without a trace. Does
    /// nothing for a Highlight that isn't there, or a Book that isn't in the
    /// Library.
    pub fn remove_highlight(&self, id: &str, highlight: &str) -> io::Result<()> {
        self.edit_state(id, |s| s.remove_highlight(highlight, now()))
            .map(drop)
    }

    /// Adds a page Comment at `place`, a spot of the Format of Book `id`,
    /// `created` in milliseconds since the Unix epoch, and returns it, still
    /// without text: it isn't in the Markup until `set_page_comment_text` gives
    /// it some. Like `add_highlight`, it adds nothing and returns `None` for a
    /// Book that isn't in the Library.
    pub fn add_page_comment(
        &self,
        id: &str,
        place: Place,
        created: u64,
    ) -> io::Result<Option<PageComment>> {
        let comment = PageComment {
            id: state::new_id(),
            place,
            created,
            text: String::new(),
        };
        let added = self.edit_state(id, |s| s.markup.page_comments.push(comment.clone()))?;
        Ok(added.then_some(comment))
    }

    /// Sets the text of page Comment `comment` of Book `id` to `text`. Empty
    /// `text` deletes the page Comment. Does nothing for a page Comment that
    /// isn't there, or a Book that isn't in the Library.
    pub fn set_page_comment_text(&self, id: &str, comment: &str, text: &str) -> io::Result<()> {
        self.edit_state(id, |s| s.set_page_comment_text(comment, text, now()))
            .map(drop)
    }

    /// Removes page Comment `comment` from Book `id`, without a trace. Does
    /// nothing for a page Comment that isn't there, or a Book that isn't in
    /// the Library.
    pub fn remove_page_comment(&self, id: &str, comment: &str) -> io::Result<()> {
        self.edit_state(id, |s| s.remove_page_comment(comment, now()))
            .map(drop)
    }

    /// The Highlight Colors to choose from, the six built-in ones (yellow
    /// first) then the Custom Colors in the order added, together with the
    /// Default Highlight Color, the color of new Highlights: yellow until the
    /// user picks another, or if the Preferences are unreadable or its Custom
    /// Color was removed. Both come from one load of the Preferences.
    pub fn highlight_colors(&self) -> HighlightColors {
        self.read_preferences().highlight_colors()
    }

    /// Makes the Highlight Color `id`, a built-in color's name or a Custom
    /// Color's ID, the Default Highlight Color. An `id` that is no Highlight
    /// Color is `InvalidInput`. Corrupt Preferences are replaced.
    pub fn set_default_highlight_color(&self, id: &str) -> io::Result<()> {
        if !self.highlight_colors().colors.iter().any(|c| c.id == id) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("{id:?} is not a Highlight Color"),
            ));
        }
        self.edit_preferences(|p| p.set_default_color(id))
    }

    /// Adds `rgb` as a Custom Color after the others, `added` in milliseconds
    /// since the Unix epoch, and returns it. There is no limit. Corrupt
    /// Preferences are replaced.
    pub fn add_custom_color(&self, rgb: Rgb, added: u64) -> io::Result<HighlightColor> {
        let mut color = None;
        self.edit_preferences(|p| color = Some(p.add_custom_color(rgb, added)))?;
        Ok(color.expect("the edit ran"))
    }

    /// Removes the Custom Color `id`. Highlights keep their color. If it was
    /// the Default Highlight Color, that is yellow again. Does nothing for a
    /// built-in color, which can't be removed, or an unknown `id`.
    pub fn remove_custom_color(&self, id: &str) -> io::Result<()> {
        self.edit_preferences(|p| p.remove_custom_color_at(id, now()))
    }

    fn read_preferences(&self) -> Preferences {
        Preferences::decode(fs::read(self.folder.colors()).ok().as_deref())
    }

    fn write_preferences(&self, preferences: &Preferences) -> io::Result<()> {
        let path = self.folder.colors();
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        write_atomically(&self.folder.staging(), &path, &preferences.encode())
    }

    fn edit_preferences(&self, change: impl FnOnce(&mut Preferences)) -> io::Result<()> {
        let _writing = self.writing();
        let mut preferences = self.read_preferences();
        change(&mut preferences);
        self.write_preferences(&preferences)
    }

    /// Carries the Preferences that older versions kept in the Books folder
    /// (and Sync may still bring) over to the shared file, merged with what is
    /// there, then deletes them (ADR-0034). Does nothing if there are none.
    fn migrate_legacy_preferences(&self) -> io::Result<()> {
        let legacy = self.folder.legacy_preferences();
        if !legacy.exists() {
            return Ok(());
        }
        let _writing = self.writing();
        let Ok(old) = fs::read(&legacy) else {
            return Ok(());
        };
        let merged = Preferences::decode(Some(&old)).merged(&self.read_preferences());
        self.write_preferences(&merged)?;
        ignore_not_found(fs::remove_file(legacy))
    }

    /// Makes `change` to the state of Book `id`, writing it if it changed.
    /// Returns whether the Book is in the Library, i.e. whether `change` ran.
    fn edit_state(&self, id: &str, change: impl FnOnce(&mut BookState)) -> io::Result<bool> {
        check_id(id)?;
        let mut books = self.catalog();
        self.take_in_synced(&mut books, id);
        self.store(&mut books, id, change)
    }

    /// The state of Book `id` among `books`, merged with what is stored now:
    /// Sync may have written it since the last listing, and a change made on
    /// the state in memory alone would overwrite that. None if the Book isn't
    /// there.
    fn take_in_synced<'a>(
        &self,
        books: &'a mut HashMap<String, BookState>,
        id: &str,
    ) -> Option<&'a mut BookState> {
        let state = books.get_mut(id)?;
        let stored = fs::read(self.folder.state_file(id))
            .ok()
            .and_then(|bytes| BookState::decode(&bytes))
            .filter(|stored| stored.id == state.id && stored != state);
        if let Some(stored) = stored {
            *state = state.merged(&stored);
        }
        Some(state)
    }

    /// Makes `change` to the state of Book `id` among `books`, and writes it
    /// if it changed; memory changes only if the write succeeds. Returns
    /// whether the Book is there.
    fn store(
        &self,
        books: &mut HashMap<String, BookState>,
        id: &str,
        change: impl FnOnce(&mut BookState),
    ) -> io::Result<bool> {
        let Some(state) = books.get_mut(id) else {
            return Ok(false);
        };
        let mut changed = state.clone();
        change(&mut changed);
        if changed != *state {
            self.folder.write_state(&changed)?;
            *state = changed;
        }
        Ok(true)
    }

    fn writing(&self) -> MutexGuard<'_, ()> {
        self.writing.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The Books, locked.
    fn catalog(&self) -> MutexGuard<'_, HashMap<String, BookState>> {
        self.books.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Gives Book `id` the Title `title`, kept in its details on this Device
    /// (ADR-0003); the File is left alone. A blank `title` restores the one
    /// stored in the File's name. Does nothing for a Book that isn't in the
    /// Library or has no details yet. An `id` that isn't an Item ID is
    /// `InvalidInput`.
    pub fn rename(&self, id: &str, title: &str) -> io::Result<()> {
        check_id(id)?;
        let Some(mut details) = self.details_of(id) else {
            return Ok(());
        };
        details.title = Some(title.to_owned());
        self.set_details(id, &details)
    }

    /// Deletes the Book `id` and its File, state and details. Deleting a Book
    /// that isn't there does nothing. An `id` that isn't an Item ID (e.g. a
    /// path) is `InvalidInput`.
    ///
    /// The File goes first, so a crash mid-delete leaves a state without a
    /// File, which is a deleted Book: `open` finishes the job.
    pub fn delete(&self, id: &str) -> io::Result<()> {
        check_id(id)?;
        let _writing = self.writing();
        let mut books = self.catalog();
        let Some(state) = books.remove(id) else {
            return Ok(());
        };
        self.details.forget(id);
        self.folder.remove(&state)
    }
}

/// The states of Books by Item ID.
fn index(states: Vec<BookState>) -> HashMap<String, BookState> {
    states.into_iter().map(|s| (s.id.clone(), s)).collect()
}

/// `id` itself, if it is an Item ID. Anything else, e.g. a path, is
/// `InvalidInput`, so an ID can't point outside the Books folder.
fn check_id(id: &str) -> io::Result<()> {
    match ItemId::parse(id) {
        Some(_) => Ok(()),
        None => Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("{id:?} is not a Book ID"),
        )),
    }
}

/// Books per thread when listing `len` of them on up to `threads`: a thread
/// isn't worth starting for fewer than `MIN_PER_THREAD`.
fn chunk_size(len: usize, threads: usize) -> usize {
    len.div_ceil(threads).max(MIN_PER_THREAD)
}

/// The details of the EPUB `file`.
fn read_epub_details(file: &Path) -> Result<Details, epub::Error> {
    let epub = Epub::open(file)?;
    Ok(Details {
        title: epub.title().map(str::to_owned),
        author: epub.author().map(str::to_owned),
        size: Size::Characters(epub.characters()),
    })
}

/// Milliseconds since the Unix epoch.
pub(crate) fn now() -> u64 {
    files::millis(SystemTime::now())
}

/// Streams the file `from` into a new file at `to`, returning the SHA-256 of
/// the bytes.
fn copy_hashed(from: &Path, to: &Path, progress: impl FnMut(u64, u64)) -> io::Result<String> {
    let mut input = File::open(from)?;
    let total = input.metadata()?.len();
    stream_hashed(&mut input, to, total, progress)
}

/// Streams `input`, `total` bytes long, into a new file at `to`, returning the
/// SHA-256 of the bytes. `progress` is called as in `Library::import`.
fn stream_hashed(
    input: &mut dyn Read,
    to: &Path,
    total: u64,
    mut progress: impl FnMut(u64, u64),
) -> io::Result<String> {
    let mut copied = 0;
    progress(copied, total);
    let mut output = File::create_new(to)?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0; 256 * 1024];
    loop {
        let n = match input.read(&mut buffer) {
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            result => result?,
        };
        if n == 0 {
            break;
        }
        hasher.update(&buffer[..n]);
        output.write_all(&buffer[..n])?;
        copied += n as u64;
        progress(copied, total);
    }
    flush_ordered(&output)?;
    Ok(hasher.finalize_hex())
}

/// Test doubles for `PdfReader` and `GalleryObserver`, and what tests of the
/// details pass wait on.
#[cfg(test)]
pub(crate) mod fixtures;

#[cfg(test)]
mod tests;
