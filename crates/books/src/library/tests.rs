use super::fixtures::{Gallery, Reads, RefusesOnce, by_date, one_page};
use super::*;
use crate::markup::{EpubPosition, PageRects, Rect};
use std::fs;
use std::sync::Arc;
use std::thread::sleep;
use std::time::Duration;

/// A fresh folder under the system temp dir, removed on drop.
struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Self {
        use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let dir = std::env::temp_dir().join(format!(
            "penta-books-test-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Relaxed)
        ));
        fs::create_dir_all(&dir).unwrap();
        Scratch(dir)
    }

    fn file(&self, name: &str, bytes: &[u8]) -> PathBuf {
        let path = self.0.join(name);
        fs::write(&path, bytes).unwrap();
        path
    }

    fn library(&self) -> Library {
        Library::open(self.0.join("library")).unwrap()
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn import(library: &Library, source: &Path) -> Result<ImportResult, ImportError> {
    library.import(source, &one_page, |_, _| {})
}

/// Imports a File that is expected to be new, reading its PDF with `reader`.
fn import_with(library: &Library, source: &Path, reader: &dyn PdfReader) -> Book {
    match library.import(source, reader, |_, _| {}).unwrap() {
        ImportResult::Imported(book) => book,
        other => panic!("expected Imported, got {other:?}"),
    }
}

/// Imports a File that is expected to be new.
fn import_new(library: &Library, source: &Path) -> Book {
    import_with(library, source, &one_page)
}

/// Returns once the clock has moved on from `now()`, so the next Import is
/// newer than the last.
fn a_millisecond_later() {
    let start = now();
    while now() == start {
        std::hint::spin_loop();
    }
}

/// A reader that reads every PDF as `details`.
fn reading(details: Details) -> impl PdfReader {
    move |_: &Path| -> Result<Details, PdfProblem> { Ok(details.clone()) }
}

/// A reader that refuses every PDF for `problem`.
fn refusing(problem: PdfProblem) -> impl PdfReader {
    move |_: &Path| -> Result<Details, PdfProblem> { Err(problem) }
}

/// How many entries of `folder` aren't hidden: of a Library, its Books.
fn visible_entries(folder: &Path) -> usize {
    fs::read_dir(folder)
        .unwrap()
        .filter(|e| {
            !e.as_ref()
                .unwrap()
                .file_name()
                .to_string_lossy()
                .starts_with('.')
        })
        .count()
}

/// `library` reopened without the details of the Books `ids`, as for a Book
/// copied in from elsewhere: details stay on the Device.
fn forget_details(scratch: &Scratch, library: Library, ids: &[&String]) -> Library {
    drop(library);
    for id in ids {
        let _ = fs::remove_file(scratch.0.join("library/.details").join(id));
    }
    scratch.library()
}

/// The bytes of a File that is a PDF.
const PDF: &[u8] = b"%PDF-abc";
// Its SHA-256.
const PDF_SHA256: &str = "1e8a7587529cc956d46dea481f38c623395a879a1179c277f476a9cdb88a540d";
/// The Item ID of no Book.
const NO_BOOK: &str = "zzzzzzzzzzzz";

#[test]
fn import_stores_a_byte_identical_file_under_its_original_name_and_a_state_beside_it() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let source = scratch.file("Paper.pdf", PDF);

    let book = import_new(&library, &source);

    assert!(ItemId::parse(&book.id).is_some());
    assert_eq!(book.path, scratch.0.join("library/Paper.pdf"));
    assert_eq!(fs::read(&book.path).unwrap(), PDF);
    assert_eq!(fs::read(&source).unwrap(), PDF);
    let state = fs::read(library.folder.state_file(&book.id)).unwrap();
    let state = BookState::decode(&state).unwrap();
    assert_eq!(state.sha256, PDF_SHA256);
    assert_eq!(state.file_name, "Paper.pdf");
    assert_eq!(state.imported, book.imported);
}

#[test]
fn import_reports_bytes_copied_until_it_reaches_the_total() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let size = 600 * 1024;
    let mut bytes = vec![7; size];
    bytes[..5].copy_from_slice(b"%PDF-");
    let source = scratch.file("big.pdf", &bytes);

    let mut reports = Vec::new();
    library
        .import(&source, &one_page, |copied, total| {
            reports.push((copied, total))
        })
        .unwrap();

    let total = size as u64;
    assert!(reports.len() > 2, "expected progress in steps: {reports:?}");
    assert!(
        reports
            .iter()
            .all(|&(copied, t)| t == total && copied <= total)
    );
    assert!(reports.windows(2).all(|w| w[0].0 <= w[1].0));
    assert_eq!(reports.last(), Some(&(total, total)));
}

#[test]
fn books_lists_newest_import_first() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let first = import_new(&library, &scratch.file("a.pdf", b"%PDF-first"));
    a_millisecond_later();
    let second = import_new(&library, &scratch.file("b.pdf", b"%PDF-second"));

    assert_eq!(library.books().unwrap(), vec![second, first]);
}

#[test]
fn an_empty_library_has_no_books() {
    let scratch = Scratch::new();
    assert_eq!(scratch.library().books().unwrap(), vec![]);
}

use crate::epub::fixtures::Fixture;

fn emma() -> Fixture {
    Fixture::new("<dc:title>Emma</dc:title><dc:creator>Jane Austen</dc:creator>")
        .chapters(&["<p>Hello</p>", "<p>world</p>"])
}

#[test]
fn a_files_id_is_its_sha256_whatever_its_size_and_format() {
    let scratch = Scratch::new();
    // The first is several read buffers long; the second is an EPUB.
    let cases = [
        (
            vec![7; 600 * 1024],
            "2e43196f0b263f8ad3a912056cc166a1a44d49baabca1e17b21034bd6202345f",
        ),
        (
            emma().bytes(),
            "31bd61dce2a109ce47ebc71e22bed63375d09269899d7b643cd032efed58ace0",
        ),
    ];
    for (i, (bytes, sha256)) in cases.iter().enumerate() {
        let source = scratch.file(&format!("{i}"), bytes);
        let copy = scratch.0.join(format!("copy{i}"));
        assert_eq!(copy_hashed(&source, &copy, |_, _| {}).unwrap(), *sha256);
        assert_eq!(fs::read(copy).unwrap(), *bytes);
    }
}

#[test]
fn an_imported_epub_is_a_book_with_format_title_author_and_size() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let bytes = emma().bytes();

    let book = import_new(&library, &scratch.file("book.epub", &bytes));

    assert_eq!(book.format(), Format::Epub);
    assert_eq!(book.title(), "Emma");
    let details = book.details.as_ref().unwrap();
    assert_eq!(details.author.as_deref(), Some("Jane Austen"));
    assert_eq!(details.size, Size::Characters(vec![5, 5]));
    // Listed that way too, and the File stays as it was.
    assert_eq!(library.books().unwrap(), std::slice::from_ref(&book));
    assert_eq!(fs::read(&book.path).unwrap(), bytes);
    assert_eq!(book.path.file_name().unwrap(), "book.epub");
}

#[test]
fn an_epub_is_recognised_by_its_content_not_its_name() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let book = import_new(&library, &scratch.file("book", &emma().bytes()));
    assert_eq!(book.format(), Format::Epub);
}

#[test]
fn a_file_that_is_neither_a_pdf_nor_an_epub_is_rejected_and_leaves_nothing() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let late_header = [vec![b' '; 1024], b"%PDF-".to_vec()].concat();
    for (name, bytes) in [
        ("notes.txt", b"hello".to_vec()),
        ("empty", Vec::new()),
        ("late.pdf", late_header),
    ] {
        let source = scratch.file(name, &bytes);
        assert_eq!(format_of(&source).unwrap(), None, "{name}");
        let rejected = import(&library, &source);
        assert!(
            matches!(rejected, Err(ImportError::UnsupportedFormat)),
            "{name}: {rejected:?}"
        );
    }

    assert_eq!(library.books().unwrap(), []);
    let stored = fs::read_dir(scratch.0.join("library")).unwrap();
    let stored = stored.filter(|e| {
        !e.as_ref()
            .unwrap()
            .file_name()
            .to_string_lossy()
            .starts_with('.')
    });
    assert_eq!(stored.count(), 0);
}

#[test]
fn a_pdf_with_leading_bytes_is_accepted() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let bytes = [vec![b' '; 1019], b"%PDF-1.7".to_vec()].concat();
    let source = scratch.file("odd.pdf", &bytes);
    assert_eq!(format_of(&source).unwrap(), Some(Format::Pdf));
    assert_eq!(import_new(&library, &source).format(), Format::Pdf);
}

#[test]
fn an_epub_without_the_extension_is_accepted_by_its_content() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let source = scratch.file("download", &emma().bytes());
    assert_eq!(format_of(&source).unwrap(), Some(Format::Epub));
    assert_eq!(import_new(&library, &source).format(), Format::Epub);
}

#[test]
fn an_epub_is_recognised_by_its_extension_in_any_case() {
    let scratch = Scratch::new();
    let source = scratch.file("Fixture.EPUB", b"not a zip");
    assert_eq!(format_of(&source).unwrap(), Some(Format::Epub));
}

#[test]
fn an_epub_without_a_title_is_titled_by_its_file_name() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let book = Fixture::new("").bytes();
    let book = import_new(&library, &scratch.file("Walden.epub", &book));
    assert_eq!(book.title(), "Walden");
    assert_eq!(book.details.unwrap().author, None);
}

#[test]
fn a_pdf_stays_a_pdf_whatever_its_name() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let book = import_new(&library, &scratch.file("paper.epub", b"%PDF-1.7 ..."));
    assert_eq!(book.format(), Format::Pdf);
    assert_eq!(library.epub_cover(&book.id).unwrap(), None);
}

#[test]
fn an_epubs_cover_is_its_declared_one_else_the_first_image_else_none() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let cover = |book: Fixture, name: &str| {
        let book = import_new(&library, &scratch.file(name, &book.bytes()));
        library.epub_cover(&book.id).unwrap()
    };

    let declared = Fixture::new("")
        .manifest(r#"<item id="i" href="c.png" media-type="image/png" properties="cover-image"/>"#)
        .chapters(&[r#"<img src="first.png"/>"#])
        .file("OEBPS/c.png", b"declared")
        .file("OEBPS/text/first.png", b"first");
    assert_eq!(cover(declared, "a.epub"), Some(b"declared".to_vec()));

    let undeclared = Fixture::new("x")
        .chapters(&[r#"<img src="first.png"/>"#])
        .file("OEBPS/text/first.png", b"first");
    assert_eq!(cover(undeclared, "b.epub"), Some(b"first".to_vec()));

    assert_eq!(cover(Fixture::new("y"), "c.epub"), None);
}

#[test]
fn the_cover_of_a_missing_book_is_none_and_of_a_bad_id_an_error() {
    let scratch = Scratch::new();
    let library = scratch.library();
    assert_eq!(library.epub_cover(NO_BOOK).unwrap(), None);
    assert!(library.epub_cover("../x").is_err());
}

#[test]
fn an_epub_already_imported_is_recognised_by_content() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let bytes = emma().bytes();
    let first = import_new(&library, &scratch.file("a.epub", &bytes));

    let again = import(&library, &scratch.file("copy of a.epub", &bytes)).unwrap();

    assert_eq!(again, ImportResult::AlreadyImported(first));
    assert_eq!(library.books().unwrap().len(), 1);
}

#[test]
fn epubs_that_cant_be_read_are_rejected_each_for_its_reason() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let drm = r#"<encryption xmlns:enc="http://www.w3.org/2001/04/xmlenc#"><enc:EncryptedData>
<enc:EncryptionMethod Algorithm="http://www.w3.org/2001/04/xmlenc#aes128-cbc"/></enc:EncryptedData></encryption>"#;
    let fixed = Fixture::new(r#"<meta property="rendition:layout">pre-paginated</meta>"#);
    let drm = emma().file("META-INF/encryption.xml", drm.as_bytes());
    let no_mimetype = crate::epub::fixtures::zip(&[("a.txt", b"a")], &[]);
    let cases: [(&str, Vec<u8>, epub::Error); 5] = [
        ("drm.epub", drm.bytes(), epub::Error::DrmProtected),
        ("fixed.epub", fixed.bytes(), epub::Error::FixedLayout),
        ("garbage.epub", b"not a zip".to_vec(), epub::Error::Invalid),
        ("empty.epub", Vec::new(), epub::Error::Invalid),
        ("zip.zip", no_mimetype, epub::Error::Invalid),
    ];

    for (name, bytes, reason) in cases {
        let rejected = import(&library, &scratch.file(name, &bytes));
        assert!(
            matches!(&rejected, Err(ImportError::Epub(why)) if *why == reason),
            "{name}: {rejected:?}"
        );
    }

    assert_eq!(library.books().unwrap(), []);
    let folders = fs::read_dir(scratch.0.join("library")).unwrap();
    let stored = folders.filter(|e| {
        !e.as_ref()
            .unwrap()
            .file_name()
            .to_string_lossy()
            .starts_with('.')
    });
    assert_eq!(stored.count(), 0);
    let staged = fs::read_dir(scratch.0.join("library/.staging")).unwrap();
    assert_eq!(staged.count(), 0);
}

#[test]
fn an_epub_opens_to_its_spine_in_reading_order_with_each_items_content() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let book = emma()
        .manifest(r#"<item id="css" href="style.css" media-type="text/css"/>"#)
        .file("OEBPS/style.css", b"p{}");
    let book = import_new(&library, &scratch.file("emma.epub", &book.bytes()));

    let epub = library.open_epub(&book.id).unwrap().unwrap();

    assert_eq!(
        epub.spine(),
        ["OEBPS/text/chapter0.xhtml", "OEBPS/text/chapter1.xhtml"]
    );
    let second = epub.resource("OEBPS/text/chapter1.xhtml").unwrap();
    assert_eq!(second.media_type, "application/xhtml+xml");
    assert!(String::from_utf8(second.bytes).unwrap().contains("world"));
    let css = epub.resource("OEBPS/style.css").unwrap();
    assert_eq!(css.media_type, "text/css");
    assert_eq!(css.bytes, b"p{}");
}

#[test]
fn an_epub_opens_to_its_table_of_contents_pointing_into_its_text() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let nav = r#"<html xmlns:epub="x"><body><nav epub:type="toc"><ol><li><a href="text/chapter1.xhtml">Second</a></li></ol></nav></body></html>"#;
    let book = emma()
        .manifest(r#"<item id="n" href="nav.xhtml" media-type="application/xhtml+xml" properties="nav"/>"#)
        .file("OEBPS/nav.xhtml", nav.as_bytes());
    let book = import_new(&library, &scratch.file("emma.epub", &book.bytes()));

    let contents = library.open_epub(&book.id).unwrap().unwrap().contents();

    assert_eq!(contents.len(), 1);
    assert_eq!(contents[0].title, "Second");
    assert_eq!(
        contents[0].place,
        Some(Place::Epub {
            spine_index: 1,
            offset: 0
        })
    );
}

#[test]
fn only_an_epub_in_the_library_opens() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let pdf = import_new(&library, &scratch.file("a.pdf", PDF));

    assert!(library.open_epub(&pdf.id).unwrap().is_none());
    assert!(library.open_epub(NO_BOOK).unwrap().is_none());
    assert!(library.open_epub("../x").is_err());
}

#[test]
fn an_epub_sorts_and_deletes_like_a_pdf() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let pdf = import_new(&library, &scratch.file("a.pdf", PDF));
    let epub = import_new(&library, &scratch.file("b.epub", &emma().bytes()));
    assert_eq!(library.books().unwrap(), [epub.clone(), pdf]);

    library.delete(&epub.id).unwrap();

    assert_eq!(library.books().unwrap().len(), 1);
    assert!(!epub.path.exists());
}

#[test]
fn a_failed_import_leaves_the_library_unchanged() {
    let scratch = Scratch::new();
    let library = scratch.library();
    import_new(&library, &scratch.file("a.pdf", PDF));

    assert!(
        library
            .import(&scratch.0.join("missing.pdf"), &one_page, |_, _| {})
            .is_err()
    );

    assert_eq!(library.books().unwrap().len(), 1);
    assert_eq!(visible_entries(&scratch.0.join("library")), 1);
    assert_eq!(
        fs::read_dir(scratch.0.join("library/.staging"))
            .unwrap()
            .count(),
        0
    );
}

#[test]
fn open_removes_leftover_staging_folders() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let leftover = scratch.0.join("library/.staging/crashed");
    fs::create_dir_all(&leftover).unwrap();
    fs::write(leftover.join("half.pdf"), b"ab").unwrap();
    drop(library);

    let library = scratch.library();

    assert!(!leftover.exists());
    assert_eq!(library.books().unwrap(), vec![]);
}

#[test]
fn importing_the_same_bytes_again_reports_the_existing_book() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let first = import_new(&library, &scratch.file("a.pdf", PDF));

    let again = import(&library, &scratch.file("b.pdf", PDF)).unwrap();

    assert_eq!(again, ImportResult::AlreadyImported(first));
}

#[test]
fn a_duplicate_import_leaves_the_library_unchanged() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let first = import_new(&library, &scratch.file("a.pdf", PDF));

    import(&library, &scratch.file("renamed.pdf", PDF)).unwrap();

    assert_eq!(library.books().unwrap(), vec![first.clone()]);
    // The File is the folder's only visible entry: no copy of the duplicate.
    let folder = first.path.parent().unwrap();
    assert_eq!(visible_entries(folder), 1);
    assert_eq!(
        fs::read_dir(scratch.0.join("library/.staging"))
            .unwrap()
            .count(),
        0
    );
}

#[test]
fn delete_deletes_the_book_and_its_file() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let keep = import_new(&library, &scratch.file("a.pdf", b"%PDF-first"));
    let gone = import_new(&library, &scratch.file("b.pdf", b"%PDF-second"));

    library.delete(&gone.id).unwrap();

    assert_eq!(library.books().unwrap(), vec![keep]);
    assert!(!gone.path.exists());
    assert_eq!(
        fs::read_dir(scratch.0.join("library/.staging"))
            .unwrap()
            .count(),
        0
    );
}

#[test]
fn deleting_a_book_that_is_not_there_does_nothing() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let kept = import_new(&library, &scratch.file("a.pdf", PDF));

    library.delete(NO_BOOK).unwrap();

    assert_eq!(library.books().unwrap(), vec![kept]);
}

#[test]
fn delete_refuses_an_id_that_points_outside_the_library() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let outside = scratch.0.join("outside");
    fs::create_dir(&outside).unwrap();

    for id in ["../outside", "", ".", ".staging", "a/b"] {
        let err = library.delete(id).unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::InvalidInput, "id {id:?}");
    }
    assert!(outside.exists());
    assert!(scratch.0.join("library/.staging").exists());
}

#[test]
fn a_deleted_book_can_be_imported_again() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let source = scratch.file("a.pdf", PDF);
    let first = import_new(&library, &source);
    library.delete(&first.id).unwrap();

    let again = import_new(&library, &source);

    assert_eq!(again.path, first.path);
    assert_eq!(library.books().unwrap(), vec![again]);
}

/// The path of the state of `book`.
fn state_path(library: &Library, book: &Book) -> PathBuf {
    library.folder.state_file(&book.id)
}

fn progress(page_index: u32, last_read: u64) -> ReadingProgress {
    ReadingProgress::pdf(page_index, 12.5, 700.25, last_read)
}

/// The Reading Progress `library` lists for `id`.
fn listed_progress(library: &Library, id: &str) -> Option<ReadingProgress> {
    let books = library.books().unwrap();
    books.into_iter().find(|d| d.id == id).unwrap().progress
}

#[test]
fn a_never_opened_book_lists_without_reading_progress() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let book = import_new(&library, &scratch.file("a.pdf", PDF));

    assert_eq!(book.progress, None);
    assert_eq!(listed_progress(&library, &book.id), None);
}

#[test]
fn saved_reading_progress_is_listed_and_survives_reopening_the_library() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let book = import_new(&library, &scratch.file("a.pdf", PDF));

    library
        .save_progress(&book.id, &progress(7, 1_000), by_date())
        .unwrap();
    assert_eq!(
        listed_progress(&library, &book.id),
        Some(progress(7, 1_000))
    );
    drop(library);

    let library = scratch.library();
    assert_eq!(
        listed_progress(&library, &book.id),
        Some(progress(7, 1_000))
    );
}

#[test]
fn saving_again_replaces_the_reading_progress_as_a_whole() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let book = import_new(&library, &scratch.file("a.pdf", PDF));

    library
        .save_progress(&book.id, &progress(7, 1_000), by_date())
        .unwrap();
    library
        .save_progress(&book.id, &progress(2, 2_000), by_date())
        .unwrap();

    assert_eq!(
        listed_progress(&library, &book.id),
        Some(progress(2, 2_000))
    );
}

#[test]
fn saving_progress_keeps_what_sync_wrote_since_the_last_listing() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let book = import_new(&library, &scratch.file("a.pdf", PDF));
    library.books().unwrap();
    // Sync writes the state as another Device left it.
    let synced = highlight(&scratch.library(), &book.id, "synced", 1);

    library
        .save_progress(&book.id, &progress(3, 2_000), by_date())
        .unwrap();
    highlight(&library, &book.id, "local", 3);

    let markup = scratch.library().markup(&book.id).unwrap();
    assert!(markup.highlights.contains(&synced));
    assert_eq!(markup.highlights.len(), 2);
    assert_eq!(
        listed_progress(&library, &book.id),
        Some(progress(3, 2_000))
    );
}

#[test]
fn the_state_and_progress_files_do_not_hide_the_file() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let book = import_new(&library, &scratch.file("a.pdf", PDF));
    library
        .save_progress(&book.id, &progress(1, 1), by_date())
        .unwrap();
    highlight(&library, &book.id, "the passage", 1);

    let listed = library.books().unwrap();

    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].path, book.path);
}

#[test]
fn the_state_is_a_hidden_file_holding_the_date_imported_and_the_markup() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let book = import_new(&library, &scratch.file("a.pdf", PDF));
    let added = highlight(&library, &book.id, "the passage", 1);

    let state = BookState::decode(&fs::read(state_path(&library, &book)).unwrap()).unwrap();

    assert_eq!(state.imported, book.imported);
    assert_eq!(state.markup.highlights, vec![added]);
    assert!(state_path(&library, &book).starts_with(scratch.0.join("library/.state")));
}

#[test]
fn saving_leaves_nothing_in_staging() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let book = import_new(&library, &scratch.file("a.pdf", PDF));

    library
        .save_progress(&book.id, &progress(1, 1), by_date())
        .unwrap();

    let staging = scratch.0.join("library/.staging");
    assert_eq!(fs::read_dir(staging).unwrap().count(), 0);
}

#[test]
fn saving_for_an_unknown_book_does_nothing_and_creates_no_state() {
    let scratch = Scratch::new();
    let library = scratch.library();

    library
        .save_progress(NO_BOOK, &progress(1, 1), by_date())
        .unwrap();

    assert!(!library.folder.state_file(NO_BOOK).exists());
    assert_eq!(library.books().unwrap(), vec![]);
}

/// The names of the Files in the Library, sorted.
fn file_names(scratch: &Scratch) -> Vec<String> {
    let mut names: Vec<_> = fs::read_dir(scratch.0.join("library"))
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|name| !name.starts_with('.'))
        .collect();
    names.sort();
    names
}

#[test]
fn the_library_folder_shows_only_the_books_and_hides_state_and_details() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let book = import_new(&library, &scratch.file("a.pdf", PDF));
    library
        .save_progress(&book.id, &progress(1, 1), by_date())
        .unwrap();
    highlight(&library, &book.id, "the passage", 1);
    library.set_default_highlight_color("Blue").unwrap();

    assert_eq!(file_names(&scratch), ["a.pdf"]);
}

#[test]
fn a_taken_name_gets_2_then_3() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let names: Vec<_> = ["one", "two", "three"]
        .map(|text| {
            let bytes = [PDF, text.as_bytes()].concat();
            let source = scratch.file("same.pdf", &bytes);
            import_new(&library, &source).path
        })
        .iter()
        .map(|path| path.file_name().unwrap().to_string_lossy().into_owned())
        .collect();

    assert_eq!(names, ["same.pdf", "same 2.pdf", "same 3.pdf"]);
    assert_eq!(
        fs::read(scratch.0.join("library/same 2.pdf")).unwrap(),
        [PDF, b"two"].concat()
    );
}

#[test]
fn a_book_renamed_outside_the_app_keeps_its_id_markup_and_progress() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let book = import_new(&library, &scratch.file("old.pdf", PDF));
    let added = highlight(&library, &book.id, "the passage", 1);
    library
        .save_progress(&book.id, &progress(3, 9), by_date())
        .unwrap();

    fs::rename(&book.path, scratch.0.join("library/new.pdf")).unwrap();

    let listed = library.books().unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].id, book.id);
    assert_eq!(listed[0].path, scratch.0.join("library/new.pdf"));
    assert_eq!(listed[0].progress, Some(progress(3, 9)));
    assert_eq!(library.markup(&book.id).unwrap().highlights, vec![added]);
    // Also after reopening, and the File can be Imported as the same Book.
    let library = scratch.library();
    assert_eq!(library.books().unwrap(), listed);
    let again = import(&library, &scratch.file("elsewhere.pdf", PDF)).unwrap();
    assert!(matches!(again, ImportResult::AlreadyImported(b) if b.id == book.id));
}

#[test]
fn a_book_renamed_and_edited_outside_the_app_is_a_new_book() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let book = import_new(&library, &scratch.file("old.pdf", PDF));
    highlight(&library, &book.id, "the passage", 1);

    fs::remove_file(&book.path).unwrap();
    fs::write(
        scratch.0.join("library/new.pdf"),
        [PDF, b" edited"].concat(),
    )
    .unwrap();

    let listed = library.books().unwrap();
    assert_eq!(listed.len(), 1);
    assert_ne!(listed[0].id, book.id);
    assert_eq!(library.markup(&listed[0].id).unwrap(), Markup::default());
    assert_eq!(library.markup(&book.id).unwrap(), Markup::default());
}

#[test]
fn a_book_edited_outside_the_app_under_its_name_stays_the_book() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let book = import_new(&library, &scratch.file("a.pdf", PDF));
    fs::write(&book.path, [PDF, b" edited"].concat()).unwrap();

    let listed = library.books().unwrap();

    assert_eq!(listed.iter().map(|b| &b.id).collect::<Vec<_>>(), [&book.id]);
}

#[test]
fn a_file_put_in_the_folder_outside_the_app_is_a_new_book_and_a_file_taken_out_is_deleted() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let book = import_new(&library, &scratch.file("a.pdf", PDF));
    fs::write(scratch.0.join("library/b.pdf"), b"%PDF-b").unwrap();
    fs::write(scratch.0.join("library/notes.txt"), b"no book").unwrap();

    let listed = library.books().unwrap();
    assert_eq!(listed.len(), 2);
    assert!(listed.iter().any(|b| b.id == book.id));

    fs::remove_file(&book.path).unwrap();
    let listed = library.books().unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].path, scratch.0.join("library/b.pdf"));
    assert!(library.book(&book.id).unwrap().is_none());
    assert!(!library.folder.state_file(&book.id).exists());
}

#[test]
fn importing_a_file_that_was_put_in_the_folder_outside_the_app_gives_that_book() {
    let scratch = Scratch::new();
    let library = scratch.library();
    fs::write(scratch.0.join("library/put.pdf"), PDF).unwrap();

    let result = import(&library, &scratch.file("a.pdf", PDF)).unwrap();

    let ImportResult::AlreadyImported(book) = result else {
        panic!("{result:?}");
    };
    assert_eq!(book.path, scratch.0.join("library/put.pdf"));
    assert_eq!(library.books().unwrap(), vec![book]);
}

#[test]
fn two_states_of_one_file_merge_into_the_lower_item_id() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let book = import_new(&library, &scratch.file("a.pdf", PDF));
    let added = highlight(&library, &book.id, "the passage", 1);
    // The same File, imported on another Device before they synced.
    let sha256 = BookState::decode(&fs::read(state_path(&library, &book)).unwrap())
        .unwrap()
        .sha256;
    fs::write(scratch.0.join("library/a 2.pdf"), PDF).unwrap();
    let twin = |id: &str| BookState {
        id: id.into(),
        file_name: "a 2.pdf".into(),
        sha256: sha256.clone(),
        imported: book.imported + 1,
        markup: Markup::default(),
        progress: None,
        changes: Default::default(),
    };
    let (low, high) = ("aaaaaaaaaaaa", "zzzzzzzzzzzy");
    // The twin has the lower ID, the Book a higher one: they swap.
    let mut kept = BookState::decode(&fs::read(state_path(&library, &book)).unwrap()).unwrap();
    fs::remove_file(state_path(&library, &book)).unwrap();
    kept.id = high.into();
    library.folder.write_state(&kept).unwrap();
    library.folder.write_state(&twin(low)).unwrap();

    let listed = library.books().unwrap();

    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].id, low);
    assert_eq!(library.markup(low).unwrap().highlights, vec![added]);
    // The lower Item ID's File stays, the spare copy goes.
    assert_eq!(file_names(&scratch), ["a 2.pdf"]);
    assert!(!library.folder.state_file(high).exists());
}

fn details(title: Option<&str>, author: Option<&str>, page_count: u32) -> Details {
    Details {
        title: title.map(str::to_owned),
        author: author.map(str::to_owned),
        size: Size::Pages(page_count),
    }
}

#[test]
fn import_keeps_the_details_the_reader_gives_and_they_survive_reopening() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let moby = details(Some("Moby-Dick"), Some("Melville"), 635);

    let book = import_with(
        &library,
        &scratch.file("a.pdf", PDF),
        &reading(moby.clone()),
    );

    assert_eq!(book.details, Some(moby.clone()));
    assert_eq!(library.books().unwrap()[0].details, Some(moby.clone()));
    let reopened = scratch.library();
    assert_eq!(reopened.books().unwrap()[0].details, Some(moby));
}

#[test]
fn a_pdf_is_read_before_anything_is_copied() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let source = scratch.file("a.pdf", PDF);
    let stored = scratch.0.join("library");
    let read = AtomicBool::new(false);
    let reader = |path: &Path| -> Result<Details, PdfProblem> {
        assert_eq!(path, source.as_path());
        assert_eq!(visible_entries(&stored), 0);
        read.store(true, Relaxed);
        Ok(details(None, None, 1))
    };

    import_with(&library, &source, &reader);
    assert!(read.load(Relaxed));
}

#[test]
fn a_pdf_the_reader_refuses_is_refused_for_its_reason_and_nothing_is_copied() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let source = scratch.file("damaged.pdf", b"%PDF-1.7 damaged");

    let unreadable = library.import(&source, &refusing(PdfProblem::Unreadable), |_, _| {});
    assert!(
        matches!(unreadable, Err(ImportError::UnreadablePdf)),
        "{unreadable:?}"
    );
    let locked = library.import(&source, &refusing(PdfProblem::Locked), |_, _| {});
    assert!(matches!(locked, Err(ImportError::LockedPdf)), "{locked:?}");

    assert_eq!(library.books().unwrap(), []);
    assert_eq!(visible_entries(&scratch.0.join("library")), 0);
    let staged = fs::read_dir(scratch.0.join("library/.staging")).unwrap();
    assert_eq!(staged.count(), 0);
}

#[test]
fn an_epub_is_read_by_the_core_and_never_by_the_reader() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let source = scratch.file("book.epub", &emma().bytes());
    let never =
        |_: &Path| -> Result<Details, PdfProblem> { panic!("an EPUB is not read by the reader") };

    let book = import_with(&library, &source, &never);

    assert_eq!(book.format(), Format::Epub);
    assert_eq!(book.title(), "Emma");
}

#[test]
fn books_without_details_are_listed_newest_first_and_only_those() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let old = import_new(&library, &scratch.file("old.pdf", b"%PDF-old"));
    a_millisecond_later();
    let new = import_new(&library, &scratch.file("new.pdf", b"%PDF-new"));
    a_millisecond_later();
    let epub = import_new(&library, &scratch.file("book.epub", &emma().bytes()));
    let kept = import_new(&library, &scratch.file("kept.pdf", b"%PDF-kept"));
    let library = forget_details(&scratch, library, &[&old.id, &new.id, &epub.id]);

    assert_eq!(
        library.books_lacking_details(),
        vec![epub.id.clone(), new.id.clone(), old.id.clone()]
    );
    assert!(!library.books_lacking_details().contains(&kept.id));
}

#[test]
fn read_details_reads_a_pdf_without_details_and_keeps_them() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let book = import_new(&library, &scratch.file("a.pdf", PDF));
    let library = forget_details(&scratch, library, &[&book.id]);
    let moby = details(Some("Moby-Dick"), Some("Melville"), 635);

    assert!(
        library
            .read_details(&book.id, &reading(moby.clone()))
            .unwrap()
    );

    let read = library.book(&book.id).unwrap().unwrap();
    assert_eq!(read.details, Some(moby.clone()));
    let reopened = scratch.library().book(&book.id).unwrap().unwrap();
    assert_eq!(reopened.details, Some(moby));
    assert!(library.books_lacking_details().is_empty());
}

#[test]
fn a_pdf_the_reader_refuses_keeps_no_details_and_is_listed_again() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let book = import_new(&library, &scratch.file("a.pdf", PDF));
    let library = forget_details(&scratch, library, &[&book.id]);

    let kept = library
        .read_details(&book.id, &refusing(PdfProblem::Locked))
        .unwrap();

    assert!(!kept);
    assert_eq!(library.book(&book.id).unwrap().unwrap().details, None);
    assert_eq!(library.books_lacking_details(), vec![book.id.clone()]);
}

#[test]
fn read_details_leaves_the_details_a_book_has() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let moby = details(Some("Moby-Dick"), None, 1);
    let book = import_with(
        &library,
        &scratch.file("a.pdf", PDF),
        &reading(moby.clone()),
    );
    let other = reading(details(Some("Other"), None, 9));

    assert!(!library.read_details(&book.id, &other).unwrap());

    let kept = library.book(&book.id).unwrap().unwrap();
    assert_eq!(kept.details, Some(moby));
}

#[test]
fn read_details_reads_nothing_outside_the_library() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let read = reading(details(None, None, 1));

    assert!(!library.read_details(NO_BOOK, &read).unwrap());
    assert!(library.read_details("../x", &read).is_err());
}

#[test]
fn a_book_edited_outside_the_app_keeps_its_id_and_has_its_details_read_again() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let moby = details(Some("Moby-Dick"), None, 1);
    let book = import_with(&library, &scratch.file("a.pdf", PDF), &reading(moby));
    assert!(library.books_lacking_details().is_empty());

    fs::write(&book.path, b"%PDF-edited").unwrap();
    let later = SystemTime::now() + Duration::from_secs(1);
    let file = File::options().write(true).open(&book.path).unwrap();
    file.set_modified(later).unwrap();

    let listed = library.books().unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].id, book.id);
    assert_eq!(listed[0].details, None);
    assert_eq!(library.books_lacking_details(), vec![book.id.clone()]);
}

#[test]
fn an_epub_put_in_the_folder_is_read_by_the_core_and_listed_as_an_epub() {
    let scratch = Scratch::new();
    let library = scratch.library();
    fs::write(scratch.0.join("library/emma.epub"), emma().bytes()).unwrap();
    let book = library.books().unwrap().remove(0);
    let never = |_: &Path| -> Result<Details, PdfProblem> { panic!("an EPUB is not a PDF") };

    assert_eq!(library.books_lacking_details(), vec![book.id.clone()]);
    assert!(library.read_details(&book.id, &never).unwrap());

    let read = library.book(&book.id).unwrap().unwrap();
    assert_eq!(read.format(), Format::Epub);
    assert_eq!(read.title(), "Emma");
    assert!(library.books_lacking_details().is_empty());
}

#[test]
fn the_pass_reads_the_details_of_a_pdf_that_lacks_them_and_tells_the_gallery() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let book = import_new(&library, &scratch.file("a.pdf", PDF));
    let library = Arc::new(forget_details(&scratch, library, &[&book.id]));
    let moby = details(Some("Moby-Dick"), Some("Melville"), 635);
    let told = Gallery::default();

    let pass = DetailsPass::start(
        library.clone(),
        Arc::new(reading(moby.clone())),
        Arc::new(told.clone()),
    );

    told.0.wait_until(|| told.0.count() >= 1);
    assert_eq!(library.book(&book.id).unwrap().unwrap().details, Some(moby));
    drop(pass);
}

#[test]
fn the_pass_tells_the_gallery_once_per_batch_not_once_per_pdf_and_reads_none_twice() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let ids: Vec<String> = (0..17)
        .map(|n| {
            let bytes = [b"%PDF-", n.to_string().as_bytes()].concat();
            import_new(&library, &scratch.file(&format!("{n}.pdf"), &bytes)).id
        })
        .collect();
    let ids: Vec<&String> = ids.iter().collect();
    let library = Arc::new(forget_details(&scratch, library, &ids));
    let reads = Reads::default();
    let told = Gallery::default();

    let pass = DetailsPass::start(
        library.clone(),
        Arc::new(reads.clone()),
        Arc::new(told.clone()),
    );

    reads.0.wait_until(|| reads.0.count() >= 17);
    // A pass runs once.
    drop(pass);
    assert_eq!(reads.0.count(), 17);
    // 16 reads are one telling, the leftover read another.
    assert!(told.0.count() >= 2);
}

#[test]
fn the_pass_tells_the_gallery_nothing_for_a_pdf_it_refuses_and_retries_it_later() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let book = import_new(&library, &scratch.file("a.pdf", PDF));
    let library = Arc::new(forget_details(&scratch, library, &[&book.id]));
    let moby = details(Some("Moby-Dick"), None, 1);
    let reader = RefusesOnce::new(moby.clone());
    let told = Gallery::default();

    let pass = DetailsPass::start(
        library.clone(),
        Arc::new(reader.clone()),
        Arc::new(told.clone()),
    );
    reader.0.wait_until(|| reader.0.count() >= 1);

    // Nothing was kept, so the Gallery is not told.
    assert_eq!(library.book(&book.id).unwrap().unwrap().details, None);
    assert_eq!(told.0.count(), 0);

    // A later pass tries the PDF again.
    drop(pass);
    let pass = DetailsPass::start(
        library.clone(),
        Arc::new(reader.clone()),
        Arc::new(told.clone()),
    );
    told.0.wait_until(|| told.0.count() >= 1);
    assert_eq!(library.book(&book.id).unwrap().unwrap().details, Some(moby));
    drop(pass);
}

#[test]
fn the_pass_reads_the_details_of_a_book_synced_in_since_the_last_listing() {
    let scratch = Scratch::new();
    let library = Arc::new(scratch.library());
    fs::write(scratch.0.join("library/b.pdf"), PDF).unwrap();
    let moby = details(Some("Moby-Dick"), None, 635);
    let told = Gallery::default();

    let pass = DetailsPass::start(
        library.clone(),
        Arc::new(reading(moby.clone())),
        Arc::new(told.clone()),
    );

    told.0.wait_until(|| told.0.count() >= 1);
    assert_eq!(library.books().unwrap()[0].details, Some(moby));
    drop(pass);
}

#[test]
fn the_listing_orders_the_books_by_id() {
    use crate::listing::SortKey;
    let scratch = Scratch::new();
    let library = scratch.library();
    let mut ids = vec![];
    for (n, title) in ["Zebra", "apple 10", "apple 2"].into_iter().enumerate() {
        let source = scratch.file("s.pdf", format!("%PDF-{n}").as_bytes());
        let book = import_new(&library, &source);
        let titled = details(Some(title), None, 1);
        library.set_details(&book.id, &titled).unwrap();
        ids.push(book.id);
        sleep(Duration::from_millis(2));
    }
    let sort = |key, reversed| Sort { key, reversed };
    let by = |key, reversed| -> Vec<String> {
        let (books, listing) = library.listing(sort(key, reversed)).unwrap();
        listing
            .order()
            .iter()
            .map(|&i| books[i].id.clone())
            .collect()
    };
    let [zebra, ten, two] = [&ids[0], &ids[1], &ids[2]].map(String::as_str);

    assert_eq!(by(SortKey::DateImported, false), [two, ten, zebra]);
    assert_eq!(by(SortKey::Title, false), [two, ten, zebra]);
    assert_eq!(by(SortKey::Title, true), [zebra, ten, two]);
}

#[test]
fn an_opened_epubs_lengths_are_its_stored_character_counts_and_no_item_is_scanned() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let bytes = emma()
        .chapters(&["<p>Hello</p>", "<p>Gr\u{fc}\u{df}e \u{1f600}</p>"])
        .bytes();
    let book = import_new(&library, &scratch.file("book.epub", &bytes));

    let epub = library.open_epub(&book.id).unwrap().unwrap();

    let Some(Size::Characters(stored)) = book.details.map(|d| d.size) else {
        panic!("an EPUB is sized in characters");
    };
    assert_eq!(epub.characters(), stored);
    assert_eq!(epub.scanned_items(), 0);
    assert_eq!(stored, [5, 8]);
    // What scanning the File gives, which the stored counts must match.
    assert_eq!(Epub::open(&book.path).unwrap().characters(), stored);
}

#[test]
fn details_are_kept_as_stored() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let book = import_new(&library, &scratch.file("a.pdf", PDF));

    library
        .set_details(&book.id, &details(Some(" "), Some(" Melville\n"), 3))
        .unwrap();

    let stored = library.book(&book.id).unwrap().unwrap().details;
    assert_eq!(stored, Some(details(None, Some("Melville"), 3)));
}

#[test]
fn details_of_a_deleted_book_are_gone_and_not_written() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let source = scratch.file("a.pdf", PDF);
    let book = import_new(&library, &source);
    let moby = details(Some("Moby-Dick"), None, 1);
    library.set_details(&book.id, &moby).unwrap();
    library.delete(&book.id).unwrap();

    library.set_details(&book.id, &moby).unwrap();

    assert!(!library.folder.state_file(&book.id).exists());
    assert!(!library.folder.details(&book.id).exists());
    assert_eq!(
        import_new(&library, &source).details,
        Some(details(None, None, 1))
    );
}

#[test]
fn a_reimport_has_the_details_the_file_has_now_not_stale_ones() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let source = scratch.file("a.pdf", PDF);
    let first = details(Some("Moby-Dick"), None, 1);
    let second = details(Some("Dracula"), Some("Stoker"), 2);
    let book = import_with(&library, &source, &reading(first.clone()));
    assert_eq!(library.books().unwrap()[0].details, Some(first));

    library.delete(&book.id).unwrap();
    assert!(library.books().unwrap().is_empty());
    let again = import_with(&library, &source, &reading(second.clone()));

    assert_eq!(again.details, Some(second.clone()));
    assert_eq!(library.books().unwrap()[0].details, Some(second));
}

#[test]
fn small_libraries_list_on_one_thread_and_large_ones_in_big_chunks() {
    assert_eq!(chunk_size(0, 8), MIN_PER_THREAD);
    assert_eq!(chunk_size(31, 8), MIN_PER_THREAD);
    assert_eq!(chunk_size(100, 8), MIN_PER_THREAD);
    assert_eq!(chunk_size(1000, 8), 125);
    assert_eq!(chunk_size(1000, 1), 1000);
}

#[test]
fn setting_details_refuses_an_id_that_points_outside_the_library() {
    let scratch = Scratch::new();
    let library = scratch.library();
    for id in ["../x", "/tmp", "", ".staging"] {
        let err = library
            .set_details(id, &details(None, None, 1))
            .unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::InvalidInput, "{id:?}");
    }
}

#[test]
fn the_title_is_the_stored_one_or_else_the_file_name_without_extension() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let book = import_new(&library, &scratch.file("scan0042.pdf", PDF));
    assert_eq!(book.title(), "scan0042");

    library
        .set_details(&book.id, &details(None, Some("Melville"), 1))
        .unwrap();
    assert_eq!(library.books().unwrap()[0].title(), "scan0042");

    library
        .set_details(&book.id, &details(Some("Moby-Dick"), None, 1))
        .unwrap();
    assert_eq!(library.books().unwrap()[0].title(), "Moby-Dick");
}

#[test]
fn percent_read_is_the_page_reached_of_the_page_count_rounded_down() {
    let book = |page_index, page_count| Book {
        id: String::new(),
        path: PathBuf::from("a.pdf"),
        sha256: String::new(),
        imported: 0,
        progress: Some(progress(page_index, 1)),
        details: Some(details(None, None, page_count)),
    };
    for (page_index, page_count, percent) in [
        (0, 4, 25),
        (3, 4, 100),
        (1, 3, 66),
        (0, 200, 0),
        (9, 4, 100),
    ] {
        let read = book(page_index, page_count).percent_read();
        assert_eq!(read, Some(percent), "page {page_index} of {page_count}");
    }
    assert_eq!(book(0, 0).percent_read(), None, "no pages");
    let never_opened = Book {
        progress: None,
        ..book(0, 4)
    };
    assert_eq!(never_opened.percent_read(), None);
    let unknown_page_count = Book {
        details: None,
        ..book(0, 4)
    };
    assert_eq!(unknown_page_count.percent_read(), None);
}

#[test]
fn epub_reading_progress_is_saved_listed_and_survives_reopening_the_library() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let book = import_new(&library, &scratch.file("book.epub", &emma().bytes()));
    assert_eq!(book.progress, None);

    library
        .save_progress(&book.id, &ReadingProgress::epub(1, 3, 1_000), by_date())
        .unwrap();
    library
        .save_progress(&book.id, &ReadingProgress::epub(1, 4, 2_000), by_date())
        .unwrap();

    for library in [&library, &scratch.library()] {
        let listed = listed_progress(library, &book.id);
        assert_eq!(listed, Some(ReadingProgress::epub(1, 4, 2_000)));
    }
}

#[test]
fn percent_read_of_an_epub_is_the_characters_reached_of_all_rounded_down() {
    let book = |spine_index, offset| Book {
        id: String::new(),
        path: PathBuf::from("a.epub"),
        sha256: String::new(),
        imported: 0,
        progress: Some(ReadingProgress::epub(spine_index, offset, 1)),
        details: Some(Details {
            title: None,
            author: None,
            size: Size::Characters(vec![30, 60, 10]),
        }),
    };
    // The characters before the item count too, and only what is read.
    for (spine_index, offset, percent) in [
        (0, 0, 0),
        (0, 29, 29),
        (1, 0, 30),
        (1, 30, 60),
        (2, 5, 95),
        (2, 10, 100),
        (2, 99, 100),
        (9, 0, 100),
    ] {
        let read = book(spine_index, offset).percent_read();
        assert_eq!(read, Some(percent), "item {spine_index}, offset {offset}");
    }
    let pdf_progress = Book {
        progress: Some(progress(0, 1)),
        ..book(0, 0)
    };
    assert_eq!(pdf_progress.percent_read(), None, "another Format's place");
    let empty = Book {
        details: Some(Details {
            size: Size::Characters(vec![0]),
            ..book(0, 0).details.unwrap()
        }),
        ..book(0, 0)
    };
    assert_eq!(empty.percent_read(), None, "no text");
}

#[test]
fn a_book_is_found_by_id_while_it_is_in_the_library() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let book = import_new(&library, &scratch.file("a.pdf", PDF));
    library
        .save_progress(&book.id, &progress(1, 1), by_date())
        .unwrap();

    let found = library.book(&book.id).unwrap();
    assert_eq!(found, Some(library.books().unwrap().remove(0)));

    library.delete(&book.id).unwrap();
    assert_eq!(library.book(&book.id).unwrap(), None);
    assert_eq!(
        library.book("../x").unwrap_err().kind(),
        io::ErrorKind::InvalidInput
    );
}

#[test]
fn saving_for_a_deleted_book_does_nothing() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let book = import_new(&library, &scratch.file("a.pdf", PDF));
    library.delete(&book.id).unwrap();

    library
        .save_progress(&book.id, &progress(1, 1), by_date())
        .unwrap();

    assert!(!library.folder.state_file(&book.id).exists());
    assert!(!library.folder.details(&book.id).exists());
}

#[test]
fn saving_refuses_an_id_that_points_outside_the_library() {
    let scratch = Scratch::new();
    let library = scratch.library();

    for id in ["../outside", "", ".staging", "a/b"] {
        let err = library
            .save_progress(id, &progress(1, 1), by_date())
            .unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::InvalidInput, "id {id:?}");
    }
}

#[test]
fn delete_deletes_the_state_along_with_the_file() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let book = import_new(&library, &scratch.file("a.pdf", PDF));
    library
        .save_progress(&book.id, &progress(3, 5), by_date())
        .unwrap();

    library.delete(&book.id).unwrap();
    assert_eq!(library.books().unwrap(), vec![]);

    // Imported again, the Book is as good as new.
    let again = import_new(&library, &scratch.file("a.pdf", PDF));
    assert_eq!(again.progress, None);
}

#[test]
fn unreadable_reading_progress_lists_as_never_opened_and_is_replaced_by_the_next_save() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let book = import_new(&library, &scratch.file("a.pdf", PDF));
    library
        .save_progress(&book.id, &progress(3, 5), by_date())
        .unwrap();
    let state = state_path(&library, &book);
    let stored = String::from_utf8(fs::read(&state).unwrap()).unwrap();
    fs::write(&state, stored.replace("3 12.5 700.25 5", "garbage")).unwrap();

    assert_eq!(listed_progress(&scratch.library(), &book.id), None);

    library
        .save_progress(&book.id, &progress(4, 6), by_date())
        .unwrap();
    assert_eq!(listed_progress(&library, &book.id), Some(progress(4, 6)));
}

/// Saves the Reading Progress of page `page` read at `last_read` for
/// Book `id`, and says whether that changed what the Gallery for `sort`
/// shows.
fn save_at(library: &Library, id: &str, page: u32, last_read: u64, sort: Sort) -> bool {
    library
        .save_progress(id, &progress(page, last_read), sort)
        .unwrap()
}

/// What `sort` lists of the Library, in order, with each percent read.
fn gallery(library: &Library, sort: Sort) -> Vec<(String, Option<u8>)> {
    let (books, listing) = library.listing(sort).unwrap();
    listing
        .order()
        .iter()
        .map(|&i| {
            let book = &books[i];
            (book.id.clone(), book.percent_read())
        })
        .collect()
}

#[test]
fn saving_progress_says_whether_the_gallery_shows_something_new_by_percent_read() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let ten_pages = reading(details(None, None, 10));
    let a = import_with(&library, &scratch.file("a.pdf", b"%PDF-a"), &ten_pages);
    let by_date = Sort {
        key: SortKey::DateImported,
        reversed: false,
    };

    assert!(save_at(&library, &a.id, 0, 100, by_date));
    // The same percent read: the Gallery shows what it did.
    assert!(!save_at(&library, &a.id, 0, 200, by_date));
    assert!(save_at(&library, &a.id, 4, 300, by_date));
}

#[test]
fn saving_progress_says_whether_the_recently_read_order_changed() {
    let scratch = Scratch::new();
    let library = scratch.library();
    // No pages, so no percent read: only the order can change.
    let no_pages = reading(details(None, None, 0));
    let a = import_with(&library, &scratch.file("a.pdf", b"%PDF-a"), &no_pages);
    let b = import_with(&library, &scratch.file("b.pdf", b"%PDF-b"), &no_pages);
    let recent = Sort {
        key: SortKey::RecentlyRead,
        reversed: false,
    };

    assert!(save_at(&library, &a.id, 0, 100, recent));
    assert!(save_at(&library, &b.id, 0, 200, recent));
    // Already on top, and nothing else was read in between.
    assert!(!save_at(&library, &b.id, 0, 250, recent));
    // Past `b`.
    assert!(save_at(&library, &a.id, 0, 300, recent));
    assert_eq!(gallery(&library, recent)[0].0, a.id);
}

#[test]
fn saving_progress_for_a_book_that_is_not_listed_says_nothing_changed() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let book = import_new(&library, &scratch.file("a.pdf", PDF));
    library.delete(&book.id).unwrap();

    assert!(
        !library
            .save_progress(&book.id, &progress(1, 1), by_date())
            .unwrap()
    );
}

#[test]
fn a_save_that_says_the_gallery_is_unchanged_leaves_it_as_it_was_in_every_sort() {
    let sorts = [SortKey::DateImported, SortKey::Title, SortKey::RecentlyRead]
        .into_iter()
        .flat_map(|key| [false, true].map(|reversed| Sort { key, reversed }));
    // (Book, page, Last Read), the Books as named below.
    let saves = [
        (0, 0, 100),
        (0, 0, 150),
        (1, 3, 200),
        (1, 3, 250),
        (0, 7, 300),
        (2, 1, 350),
        (2, 1, 360),
        (1, 0, 400),
        (0, 7, 410),
        (2, 9, 420),
        (1, 9, 430),
        (0, 2, 440),
        (2, 4, 450),
    ];
    for sort in sorts {
        let scratch = Scratch::new();
        let library = scratch.library();
        let ten_pages = reading(details(None, None, 10));
        let ids: Vec<String> = ["a", "b", "c"]
            .into_iter()
            .map(|name| {
                let source =
                    scratch.file(&format!("{name}.pdf"), format!("%PDF-{name}").as_bytes());
                import_with(&library, &source, &ten_pages).id
            })
            .collect();

        let mut unchanged = 0;
        for (book, page, last_read) in saves {
            let before = gallery(&library, sort);
            let changed = save_at(&library, &ids[book], page, last_read, sort);
            if !changed {
                unchanged += 1;
                assert_eq!(gallery(&library, sort), before, "{sort:?}");
            }
        }
        assert!(unchanged > 0, "{sort:?}: nothing was called unchanged");
    }
}

mod colors;
mod markup;
use markup::highlight;

#[test]
fn a_re_imported_book_is_the_newest_again() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let source = scratch.file("a.pdf", b"%PDF-first");
    let first = import_new(&library, &source);
    sleep(Duration::from_millis(5));
    let second = import_new(&library, &scratch.file("b.pdf", b"%PDF-second"));
    sleep(Duration::from_millis(5));
    library.delete(&first.id).unwrap();

    let again = import_new(&library, &source);

    assert_eq!(library.books().unwrap(), vec![again, second]);
}

#[test]
fn imports_on_several_threads_are_all_listed() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let sources: Vec<_> = (0..8)
        .map(|n| scratch.file(&format!("{n}.pdf"), format!("%PDF-book {n}").as_bytes()))
        .collect();

    std::thread::scope(|scope| {
        for source in &sources {
            scope.spawn(|| import_new(&library, source));
        }
    });

    assert_eq!(library.books().unwrap().len(), 8);
    assert_eq!(scratch.library().books().unwrap().len(), 8);
}

/// Imports `count` distinct Books and saves Reading Progress for each.
fn library_of_opened_books(scratch: &Scratch, count: u32) -> Library {
    let library = scratch.library();
    for n in 0..count {
        let source = scratch.file("source.pdf", format!("%PDF-book {n}").as_bytes());
        let book = import_new(&library, &source);
        library
            .save_progress(&book.id, &progress(n, u64::from(n) + 1), by_date())
            .unwrap();
    }
    library
}

#[test]
fn saving_reading_progress_keeps_no_history() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let book = import_new(&library, &scratch.file("a.pdf", PDF));

    for n in 0..1_000 {
        library
            .save_progress(&book.id, &progress(n % 300, u64::from(n) + 1), by_date())
            .unwrap();
    }

    let stored = fs::read(state_path(&library, &book)).unwrap();
    assert!(stored.len() < 400, "state is {} bytes", stored.len());
    assert_eq!(
        listed_progress(&library, &book.id),
        Some(progress(999 % 300, 1_000))
    );
}

/// Debug timings mean nothing: run with
/// `cargo test --release -- --ignored listing_1000`.
#[test]
#[ignore = "timing budget; run in a release build"]
fn listing_1000_books_with_reading_progress_takes_under_100_ms() {
    let scratch = Scratch::new();
    let library = library_of_opened_books(&scratch, 1_000);

    let start = std::time::Instant::now();
    let books = library.books().unwrap();
    let elapsed = start.elapsed();

    assert_eq!(books.len(), 1_000);
    assert!(books.iter().all(|d| d.progress.is_some()));
    assert!(elapsed < Duration::from_millis(100), "took {elapsed:?}");
}

#[test]
fn rename_changes_the_title_and_survives_reopening() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let source = scratch.file("a.pdf", PDF);
    let book = import_with(&library, &source, &reading(details(Some("Old"), None, 1)));
    library.rename(&book.id, "  New\nname ").unwrap();
    assert_eq!(library.books().unwrap()[0].title(), "New name");
    drop(library);
    assert_eq!(scratch.library().books().unwrap()[0].title(), "New name");
}

#[test]
fn renaming_to_blank_falls_back_to_the_file_name() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let source = scratch.file("a.pdf", PDF);
    let book = import_with(&library, &source, &reading(details(Some("Old"), None, 1)));
    library.rename(&book.id, " ").unwrap();
    assert_eq!(library.books().unwrap()[0].title(), "a");
}
