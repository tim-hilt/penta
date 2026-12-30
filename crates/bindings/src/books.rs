//! The Books (`interface/books.bind`, ADR-0049): the Library, the Reader's helpers (Book
//! Search, Table of Contents, Jump) and Markup. The rules live in `penta-books`; this holds what
//! the interface adds: the flat Book and match records, the client's callbacks over owned
//! values, and the objects around the core's.

use penta_base::highlight_colors::{HighlightColor, HighlightColors};
use penta_books::book_text::{self, Found};
use penta_books::contents::{self, ContentsEntry, Entry, Position};
use penta_books::details::{Details, Size};
use penta_books::epub;
use penta_books::jump;
use penta_books::library::{Book as CoreBook, DetailsPass};
use penta_books::library::{ImportError, PdfProblem};
use penta_books::listing::Sort;
use penta_books::markup::{Anchor, EpubPosition, Highlight, Markup, PageComment, Rgb};
use penta_books::progress::{Place, ReadingProgress};
use penta_books::search::Query;
use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

/// The error crossing the boundary: the system's message for what failed, or, for
/// an Import, why the File isn't one the app reads.
#[derive(Debug)]
pub enum LibraryError {
    Failed { message: String },
    InvalidEpub,
    DrmProtectedEpub,
    FixedLayoutEpub,
    UnsupportedFormat,
    UnreadablePdf,
    LockedPdf,
}

impl std::fmt::Display for LibraryError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Failed { message } => f.write_str(message),
            Self::InvalidEpub => epub::Error::Invalid.fmt(f),
            Self::DrmProtectedEpub => epub::Error::DrmProtected.fmt(f),
            Self::FixedLayoutEpub => epub::Error::FixedLayout.fmt(f),
            Self::UnsupportedFormat => ImportError::UnsupportedFormat.fmt(f),
            Self::UnreadablePdf => ImportError::UnreadablePdf.fmt(f),
            Self::LockedPdf => ImportError::LockedPdf.fmt(f),
        }
    }
}

impl From<std::io::Error> for LibraryError {
    fn from(e: std::io::Error) -> Self {
        Self::Failed {
            message: e.to_string(),
        }
    }
}

impl From<ImportError> for LibraryError {
    fn from(e: ImportError) -> Self {
        match e {
            ImportError::Io(e) => e.into(),
            ImportError::Epub(epub::Error::Invalid) => Self::InvalidEpub,
            ImportError::Epub(epub::Error::DrmProtected) => Self::DrmProtectedEpub,
            ImportError::Epub(epub::Error::FixedLayout) => Self::FixedLayoutEpub,
            ImportError::UnsupportedFormat => Self::UnsupportedFormat,
            ImportError::UnreadablePdf => Self::UnreadablePdf,
            ImportError::LockedPdf => Self::LockedPdf,
        }
    }
}

/// A Book in the Library: the core's with its computed Title, percent read, Format,
/// Author and page count.
pub struct Book {
    pub id: String,
    pub path: String,
    pub sha256: String,
    pub format: penta_books::details::Format,
    pub imported: u64,
    pub progress: Option<ReadingProgress>,
    pub title: String,
    pub author: Option<String>,
    pub page_count: Option<u32>,
    pub percent_read: Option<u8>,
}

impl From<CoreBook> for Book {
    fn from(d: CoreBook) -> Self {
        Self {
            title: d.title(),
            percent_read: d.percent_read(),
            format: d.format(),
            id: d.id,
            path: d.path.to_string_lossy().into_owned(),
            sha256: d.sha256,
            imported: d.imported,
            progress: d.progress,
            author: d.details.as_ref().and_then(|x| x.author.clone()),
            page_count: d.details.and_then(|x| match x.size {
                Size::Pages(pages) => Some(pages),
                Size::Characters(_) => None,
            }),
        }
    }
}

/// The text around a match, in UTF-16 units: `penta_books::search::Excerpt`, flat.
pub struct SearchExcerpt {
    pub text: String,
    pub matched_start: u64,
    pub matched_end: u64,
}

/// A match of a Book Search, flat: `penta_books::book_text::Found`.
pub struct FoundMatch {
    pub number: u64,
    pub chunk: u32,
    pub start: u64,
    pub end: u64,
    pub text_start: u64,
    pub text_end: u64,
    pub excerpt: SearchExcerpt,
    pub section: Option<Entry>,
}

impl From<Found> for FoundMatch {
    fn from(found: Found) -> Self {
        Self {
            number: found.number,
            chunk: found.chunk,
            start: found.range.start,
            end: found.range.end,
            text_start: found.text.start,
            text_end: found.text.end,
            excerpt: SearchExcerpt {
                text: found.excerpt.text,
                matched_start: found.excerpt.matched.start as u64,
                matched_end: found.excerpt.matched.end as u64,
            },
            section: found.section,
        }
    }
}

/// What a client's PDF engine reads out of an open PDF's pages: `book_text::PdfPages`
/// over the owned values that cross the boundary.
pub trait PdfPages: Send + Sync {
    fn page_text(&self, index: u32) -> Option<String>;
    fn page_number(&self, index: u32) -> String;
    fn place_of_match(&self, index: u32, start: u64, end: u64) -> Option<Place>;
}

/// Adapts the client's pages to the core's.
struct Pages(Arc<dyn PdfPages>);

impl book_text::PdfPages for Pages {
    fn page_text(&self, index: u32) -> Option<String> {
        self.0.page_text(index)
    }

    fn page_number(&self, index: u32) -> String {
        self.0.page_number(index)
    }

    fn place_of_match(&self, index: u32, range: std::ops::Range<usize>) -> Option<Place> {
        self.0
            .place_of_match(index, range.start as u64, range.end as u64)
    }
}

/// A Book's text as the Book Search searches it.
pub struct BookText(Arc<book_text::BookText>);

impl BookText {
    pub fn epub(book: Arc<EpubBook>) -> Self {
        Self(Arc::new(book_text::BookText::epub(book.0.clone())))
    }

    pub fn pdf(pages: u32, reader: Arc<dyn PdfPages>) -> Self {
        Self(Arc::new(book_text::BookText::pdf(
            pages,
            Arc::new(Pages(reader)),
        )))
    }

    pub fn length(&self) -> u64 {
        self.0.length()
    }

    pub fn chunk(&self, index: u32) -> Option<book_text::Chunk> {
        self.0.chunk(index)
    }

    pub fn chunk_containing(&self, offset: u64) -> Option<book_text::Chunk> {
        self.0.chunk_containing(offset)
    }

    pub fn text(&self, index: u32) -> Option<String> {
        self.0.text(index)
    }

    pub fn page_number(&self, index: u32) -> Option<String> {
        self.0.page_number(index)
    }

    pub fn search(&self, query: Query, contents: Arc<TableOfContents>) -> Arc<SearchSession> {
        Arc::new(SearchSession(self.0.search(query, contents.0.clone())))
    }
}

/// One Book Search over a `BookText`.
pub struct SearchSession(book_text::Search);

impl SearchSession {
    pub fn next(&self) -> Option<Vec<FoundMatch>> {
        Some(self.0.next()?.into_iter().map(Into::into).collect())
    }

    pub fn number_at(&self, offset: u64) -> Option<u64> {
        self.0.number_at(offset)
    }
}

/// A file of an EPUB, see `penta_books::epub::Resource`.
pub struct EpubResource {
    pub bytes: Vec<u8>,
    pub media_type: String,
}

/// An EPUB opened for reading.
pub struct EpubBook(Arc<epub::Epub>);

impl EpubBook {
    pub fn spine(&self) -> Vec<String> {
        self.0.spine().to_vec()
    }

    pub fn text(&self, index: u32) -> Option<String> {
        self.0.text(index as usize)
    }

    pub fn text_lengths(&self) -> Vec<u64> {
        self.0.characters()
    }

    pub fn fraction(&self, place: Place) -> Option<f64> {
        let Place::Epub {
            spine_index,
            offset,
        } = place
        else {
            return None;
        };
        Some(penta_books::fraction::fraction(
            &self.0.characters(),
            spine_index,
            offset,
        ))
    }

    pub fn place_at(&self, fraction: f64) -> Place {
        let (spine_index, offset) =
            penta_books::fraction::position_at(&self.0.characters(), fraction);
        Place::Epub {
            spine_index,
            offset,
        }
    }

    pub fn table_of_contents(&self) -> Arc<TableOfContents> {
        Arc::new(TableOfContents(Arc::new(contents::TableOfContents::new(
            self.0.contents(),
        ))))
    }

    pub fn locate(&self, path: &str, fragment: Option<&str>) -> Option<Place> {
        self.0.locate(path, fragment)
    }

    pub fn relocate(
        &self,
        start: EpubPosition,
        end: EpubPosition,
        quoted_text: &str,
    ) -> Option<Anchor> {
        let (start, end) = self.0.relocate(start, end, quoted_text)?;
        Some(Anchor::Epub { start, end })
    }

    pub fn resource(&self, path: &str) -> Option<EpubResource> {
        let resource = self.0.resource(path)?;
        Some(EpubResource {
            bytes: resource.bytes,
            media_type: resource.media_type,
        })
    }
}

/// A Table of Contents, see `penta_books::contents::TableOfContents`.
pub struct TableOfContents(Arc<contents::TableOfContents>);

impl TableOfContents {
    pub fn new(entries: Vec<ContentsEntry>) -> Self {
        Self(Arc::new(contents::TableOfContents::new(entries)))
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn chapters(&self) -> Vec<Entry> {
        self.0.chapters()
    }

    pub fn position(&self, place: Place) -> Option<Position> {
        self.0.position(place)
    }

    pub fn chapter_title(&self, place: Place) -> Option<String> {
        self.0.chapter_title(place).map(str::to_owned)
    }
}

/// Told when the JumpHistory's Back place changes.
pub trait BackObserver: Send + Sync {
    fn back_place_changed(&self, place: Option<Place>);
}

/// `jump::JumpHistory` behind a lock, so each call is cheap enough for every scroll, and
/// the observer is told about Back place changes outside it.
pub struct JumpHistory {
    history: Mutex<jump::JumpHistory>,
    observer: Arc<dyn BackObserver>,
}

impl JumpHistory {
    pub fn new(observer: Arc<dyn BackObserver>) -> Self {
        Self {
            history: Mutex::default(),
            observer,
        }
    }

    pub fn back_place(&self) -> Option<Place> {
        self.history().back_place()
    }

    pub fn jump(&self, place: Place, from: Option<Place>) -> bool {
        self.change(|h| h.jump(place, from))
    }

    pub fn go_back(&self) -> Option<Place> {
        self.change(|h| h.go_back())
    }

    pub fn begin_session(&self, at: Option<Place>) {
        self.change(|h| h.begin_session(at))
    }

    pub fn end_session(&self) {
        self.change(|h| h.end_session())
    }

    pub fn did_move(&self) {
        self.change(|h| h.did_move())
    }

    pub fn did_scroll(&self, to: Place) {
        self.change(|h| h.did_scroll(to))
    }

    fn history(&self) -> MutexGuard<'_, jump::JumpHistory> {
        self.history.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Applies `change` under the lock and tells the observer when the Back
    /// place moved, after releasing it.
    fn change<T>(&self, change: impl FnOnce(&mut jump::JumpHistory) -> T) -> T {
        let (result, was, is) = {
            let mut history = self.history();
            let was = history.back_place();
            let result = change(&mut history);
            (result, was, history.back_place())
        };
        if is != was {
            self.observer.back_place_changed(is);
        }
        result
    }
}

/// The Library as `Library::listing` lists it: the Books, newest Import
/// first, and their order in a `Sort`. One call makes both, so they can't
/// disagree.
pub struct ListedLibrary {
    pub books: Vec<Book>,
    pub order: Vec<u32>,
}

/// What an Import did: the core's, with the Book as the client sees it.
pub enum ImportResult {
    Imported(Book),
    AlreadyImported(Book),
}

/// Receives the progress of an Import.
pub trait ImportProgress: Send + Sync {
    fn report(&self, copied: u64, total: u64);
}

/// What a PDF says about itself, as a `PdfReader` reads it.
pub struct PdfDetails {
    pub title: Option<String>,
    pub author: Option<String>,
    pub page_count: u32,
}

/// Reads what a PDF says about itself: `penta_books::library::PdfReader` over owned values.
pub trait PdfReader: Send + Sync {
    fn read(&self, path: String) -> Result<PdfDetails, PdfProblem>;
}

/// Told when the Gallery should list the Library again.
pub trait GalleryObserver: Send + Sync {
    fn gallery_changed(&self);
}

/// Adapts the client's reader to the core's.
struct Reader(Arc<dyn PdfReader>);

impl penta_books::library::PdfReader for Reader {
    fn read(&self, path: &Path) -> Result<Details, PdfProblem> {
        let pdf = self.0.read(path.to_string_lossy().into_owned())?;
        Ok(Details {
            title: pdf.title,
            author: pdf.author,
            size: Size::Pages(pdf.page_count),
        })
    }
}

/// Adapts the client's observer to the core's.
struct Gallery(Arc<dyn GalleryObserver>);

impl penta_books::library::GalleryObserver for Gallery {
    fn gallery_changed(&self) {
        self.0.gallery_changed()
    }
}

/// The Library folder, see `penta_books::library::Library`.
pub struct Library {
    core: Arc<penta_books::library::Library>,
    /// The pass that reads missing details on a background thread, see
    /// `read_missing_details`.
    details_pass: Mutex<Option<DetailsPass>>,
}

impl Library {
    pub fn open(root: &str) -> Result<Self, LibraryError> {
        Ok(Self {
            core: Arc::new(penta_books::library::Library::open(root)?),
            details_pass: Mutex::new(None),
        })
    }

    pub fn import_file(
        &self,
        source: &str,
        reader: Arc<dyn PdfReader>,
        progress: Arc<dyn ImportProgress>,
    ) -> Result<ImportResult, LibraryError> {
        let result = self
            .core
            .import(Path::new(source), &Reader(reader), |copied, total| {
                progress.report(copied, total)
            })?;
        Ok(match result {
            penta_books::library::ImportResult::Imported(book) => {
                ImportResult::Imported(book.into())
            }
            penta_books::library::ImportResult::AlreadyImported(book) => {
                ImportResult::AlreadyImported(book.into())
            }
        })
    }

    pub fn read_missing_details(
        &self,
        reader: Arc<dyn PdfReader>,
        observer: Arc<dyn GalleryObserver>,
    ) {
        *self
            .details_pass
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = Some(DetailsPass::start(
            self.core.clone(),
            Arc::new(Reader(reader)),
            Arc::new(Gallery(observer)),
        ));
    }

    pub fn rename(&self, id: &str, title: &str) -> Result<(), LibraryError> {
        Ok(self.core.rename(id, title)?)
    }

    pub fn delete(&self, id: &str) -> Result<(), LibraryError> {
        Ok(self.core.delete(id)?)
    }

    pub fn open_epub(&self, id: &str) -> Result<Option<Arc<EpubBook>>, LibraryError> {
        Ok(self
            .core
            .open_epub(id)?
            .map(|epub| Arc::new(EpubBook(Arc::new(epub)))))
    }

    pub fn epub_cover(&self, id: &str) -> Result<Option<Vec<u8>>, LibraryError> {
        Ok(self.core.epub_cover(id)?)
    }

    pub fn save_progress(
        &self,
        id: &str,
        progress: ReadingProgress,
        sort: Sort,
    ) -> Result<bool, LibraryError> {
        Ok(self.core.save_progress(id, &progress, sort)?)
    }

    pub fn markup(&self, id: &str) -> Result<Markup, LibraryError> {
        Ok(self.core.markup(id)?)
    }

    pub fn add_highlight(
        &self,
        id: &str,
        anchor: Anchor,
        quoted_text: &str,
        color: Rgb,
        created: u64,
    ) -> Result<Option<Highlight>, LibraryError> {
        Ok(self
            .core
            .add_highlight(id, anchor, quoted_text, color, created)?)
    }

    pub fn set_highlight_color(
        &self,
        id: &str,
        highlight: &str,
        color: Rgb,
    ) -> Result<(), LibraryError> {
        Ok(self.core.set_highlight_color(id, highlight, color)?)
    }

    pub fn set_highlight_comment(
        &self,
        id: &str,
        highlight: &str,
        comment: &str,
    ) -> Result<(), LibraryError> {
        Ok(self.core.set_highlight_comment(id, highlight, comment)?)
    }

    pub fn remove_highlight(&self, id: &str, highlight: &str) -> Result<(), LibraryError> {
        Ok(self.core.remove_highlight(id, highlight)?)
    }

    pub fn add_page_comment(
        &self,
        id: &str,
        place: Place,
        created: u64,
    ) -> Result<Option<PageComment>, LibraryError> {
        Ok(self.core.add_page_comment(id, place, created)?)
    }

    pub fn set_page_comment_text(
        &self,
        id: &str,
        comment: &str,
        text: &str,
    ) -> Result<(), LibraryError> {
        Ok(self.core.set_page_comment_text(id, comment, text)?)
    }

    pub fn remove_page_comment(&self, id: &str, comment: &str) -> Result<(), LibraryError> {
        Ok(self.core.remove_page_comment(id, comment)?)
    }

    pub fn highlight_colors(&self) -> HighlightColors {
        self.core.highlight_colors()
    }

    pub fn set_default_highlight_color(&self, id: &str) -> Result<(), LibraryError> {
        Ok(self.core.set_default_highlight_color(id)?)
    }

    pub fn add_custom_color(&self, rgb: Rgb, added: u64) -> Result<HighlightColor, LibraryError> {
        Ok(self.core.add_custom_color(rgb, added)?)
    }

    pub fn remove_custom_color(&self, id: &str) -> Result<(), LibraryError> {
        Ok(self.core.remove_custom_color(id)?)
    }

    pub fn listing(&self, sort: Sort) -> Result<ListedLibrary, LibraryError> {
        let (books, listing) = self.core.listing(sort)?;
        Ok(ListedLibrary {
            order: listing.order().iter().map(|&i| i as u32).collect(),
            books: books.into_iter().map(Into::into).collect(),
        })
    }

    pub fn book(&self, id: &str) -> Result<Option<Book>, LibraryError> {
        Ok(self.core.book(id)?.map(Into::into))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use penta_books::listing::SortKey;
    use penta_books::search::WordMatch;
    use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
    use std::time::Duration;

    #[test]
    fn a_book_text_is_searched_chunk_by_chunk_through_the_ffi() {
        /// Reads each page's text once, and remembers how often it was asked.
        struct Pages(AtomicUsize);
        impl PdfPages for Pages {
            fn page_text(&self, _: u32) -> Option<String> {
                self.0.fetch_add(1, Relaxed);
                Some("apple".to_owned())
            }
            fn page_number(&self, index: u32) -> String {
                (index + 1).to_string()
            }
            fn place_of_match(&self, index: u32, _: u64, _: u64) -> Option<Place> {
                Some(Place::Pdf {
                    page_index: index,
                    x: 0.0,
                    y: 720.0,
                })
            }
        }

        let text = BookText::pdf(2, Arc::new(Pages(AtomicUsize::new(0))));
        let contents = Arc::new(TableOfContents::new(vec![]));
        let session = text.search(
            Query {
                text: "apple".to_owned(),
                case_sensitive: false,
                word_match: WordMatch::Contains,
            },
            contents.clone(),
        );

        let first = session.next().unwrap();
        assert_eq!(first.len(), 1);
        assert_eq!((first[0].chunk, first[0].start, first[0].end), (0, 0, 5));
        assert_eq!(first[0].text_start, 0);
        assert_eq!(session.next().unwrap().len(), 1);
        assert!(session.next().is_none());

        // Each page was read once for both chunks' searches together.
        assert_eq!(text.chunk(1).unwrap().length, 5);
        assert_eq!(text.chunk_containing(5).unwrap().index, 1);
        assert_eq!(session.number_at(5), Some(1));
    }

    /// The Back places that the FFI JumpHistory reports through `BackObserver`.
    #[derive(Default)]
    struct BackPlaces(Mutex<Vec<Option<Place>>>);

    impl BackObserver for BackPlaces {
        fn back_place_changed(&self, place: Option<Place>) {
            self.0.lock().unwrap().push(place);
        }
    }

    impl BackPlaces {
        fn places(&self) -> Vec<Option<Place>> {
            self.0.lock().unwrap().clone()
        }
    }

    fn pdf(page_index: u32, y: f64) -> Place {
        Place::Pdf {
            page_index,
            x: 0.0,
            y,
        }
    }

    #[test]
    fn a_jump_reports_the_back_place_when_it_appears_and_back_when_it_goes() {
        let places = Arc::new(BackPlaces::default());
        let history = JumpHistory::new(places.clone());
        // A Jump that changes nothing reports nothing.
        history.jump(pdf(10, 700.0), None);
        history.jump(pdf(10, 700.0), Some(pdf(10, 700.0)));
        assert!(places.places().is_empty());

        history.jump(pdf(10, 700.0), Some(pdf(1, 700.0)));
        assert_eq!(places.places(), [Some(pdf(1, 700.0))]);
        assert_eq!(history.go_back(), Some(pdf(1, 700.0)));
        assert_eq!(places.places(), [Some(pdf(1, 700.0)), None]);
        // A Back without a Back place reports nothing.
        history.go_back();
        assert_eq!(places.places().len(), 2);
    }

    #[test]
    fn a_scroll_that_ends_back_reports_it_going() {
        let places = Arc::new(BackPlaces::default());
        let history = JumpHistory::new(places.clone());
        history.jump(pdf(10, 700.0), Some(pdf(1, 700.0)));
        history.did_scroll(pdf(11, 700.0));
        assert_eq!(places.places(), [Some(pdf(1, 700.0))]);
        history.did_scroll(pdf(12, 700.0));
        assert_eq!(places.places(), [Some(pdf(1, 700.0)), None]);
    }

    #[test]
    fn a_session_reports_its_back_place_once() {
        let places = Arc::new(BackPlaces::default());
        let history = JumpHistory::new(places.clone());
        history.begin_session(Some(pdf(1, 700.0)));
        history.did_move();
        assert_eq!(places.places(), [Some(pdf(1, 700.0))]);
        // Reveals, scrolls and ending the session leave the Back place alone.
        history.did_move();
        history.did_scroll(pdf(20, 700.0));
        history.end_session();
        assert_eq!(places.places().len(), 1);
    }

    #[test]
    fn the_library_lists_its_books_by_id_in_order() {
        let dir =
            std::env::temp_dir().join(format!("penta-books-ffi-listing-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let library = Library::open(&dir.join("library").display().to_string()).unwrap();
        let mut ids = vec![];
        let books = [
            ("Zebra", None),
            ("apple 10", Some("Émile Zola")),
            ("apple 2", None),
        ];
        for (n, (title, author)) in books.into_iter().enumerate() {
            let source = dir.join(format!("{n}.pdf"));
            std::fs::write(&source, format!("%PDF-{n}")).unwrap();
            let path = source.display().to_string();
            let reader = Reads {
                title: Some(title.to_owned()),
                author: author.map(str::to_owned),
            };
            let Ok(ImportResult::Imported(book)) =
                library.import_file(&path, Arc::new(reader), Arc::new(NoProgress))
            else {
                panic!("import")
            };
            ids.push(book.id);
            std::thread::sleep(Duration::from_millis(2));
        }
        let listed = |key, reversed| {
            let listed = library.listing(Sort { key, reversed }).unwrap();
            let books = listed.books;
            (listed.order.into_iter())
                .map(|i| books[i as usize].id.clone())
                .collect::<Vec<_>>()
        };
        let [zebra, ten, two] = [&ids[0], &ids[1], &ids[2]].map(String::as_str);
        assert_eq!(listed(SortKey::DateImported, false), [two, ten, zebra]);
        assert_eq!(listed(SortKey::Title, false), [two, ten, zebra]);
        assert_eq!(listed(SortKey::Title, true), [zebra, ten, two]);
        std::fs::remove_dir_all(dir).unwrap();
    }

    /// The Library's Books, in the order the Gallery lists them by default.
    fn listed_books(library: &Library) -> Vec<Book> {
        let sort = Sort {
            key: SortKey::DateImported,
            reversed: false,
        };
        library.listing(sort).unwrap().books
    }

    struct NoProgress;

    impl ImportProgress for NoProgress {
        fn report(&self, _: u64, _: u64) {}
    }

    /// Reads every PDF as one page, with `title` and `author`.
    #[derive(Default)]
    struct Reads {
        title: Option<String>,
        author: Option<String>,
    }

    impl PdfReader for Reads {
        fn read(&self, _: String) -> Result<PdfDetails, PdfProblem> {
            Ok(PdfDetails {
                title: self.title.clone(),
                author: self.author.clone(),
                page_count: 1,
            })
        }
    }

    /// Refuses every PDF.
    struct Refuses(PdfProblem);

    impl PdfReader for Refuses {
        fn read(&self, _: String) -> Result<PdfDetails, PdfProblem> {
            Err(self.0)
        }
    }

    #[test]
    fn import_refuses_a_file_that_is_neither_a_pdf_nor_an_epub() {
        let dir =
            std::env::temp_dir().join(format!("penta-books-ffi-format-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let source = dir.join("notes.txt");
        std::fs::write(&source, b"hello").unwrap();
        let path = source.display().to_string();
        let library = Library::open(&dir.join("library").display().to_string()).unwrap();

        let refused = library.import_file(&path, Arc::new(Reads::default()), Arc::new(NoProgress));
        assert!(matches!(refused, Err(LibraryError::UnsupportedFormat)));
        assert_eq!(listed_books(&library).len(), 0);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_pdf_the_reader_refuses_is_refused_with_its_reason() {
        let dir =
            std::env::temp_dir().join(format!("penta-books-ffi-refused-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let source = dir.join("locked.pdf");
        std::fs::write(&source, b"%PDF-1.7 locked").unwrap();
        let path = source.display().to_string();
        let library = Library::open(&dir.join("library").display().to_string()).unwrap();

        let refused = library.import_file(
            &path,
            Arc::new(Refuses(PdfProblem::Locked)),
            Arc::new(NoProgress),
        );
        assert!(matches!(refused, Err(LibraryError::LockedPdf)));
        assert_eq!(listed_books(&library).len(), 0);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
