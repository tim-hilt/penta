//! Benchmarks for what reads an EPUB and lists a Library (`make bench`;
//! procedure and results: docs/performance-benchmarks.md): opening a large
//! EPUB, reading the text of its chapters, a Book Search over it, and listing
//! a large Library. They are the baseline for replacing the inflate, XML and
//! Unicode code. No fixture is committed: the EPUB is generated, with
//! DEFLATEd chapters.

use crate::book_text::BookText;
use crate::contents::TableOfContents;
use crate::epub::Epub;
use crate::epub::fixtures::Fixture;
use crate::library::fixtures::one_page;
use crate::library::{Library, PdfReader};
use crate::listing::{Sort, SortKey};
use crate::search::{Query, WordMatch};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

const CHAPTERS: usize = 200;
/// Words per chapter: 200 chapters of about 17 KB make a long novel's 3.4 MB.
const WORDS: usize = 3000;
const BOOKS: usize = 500;
const RUNS: usize = 5;

/// What the paragraphs are made of, with accents for the Unicode handling.
const VOCABULARY: [&str; 32] = [
    "the",
    "of",
    "and",
    "a",
    "to",
    "in",
    "was",
    "he",
    "she",
    "that",
    "it",
    "with",
    "river",
    "morning",
    "light",
    "café",
    "naïve",
    "über",
    "résumé",
    "silence",
    "walked",
    "toward",
    "window",
    "letter",
    "garden",
    "remembered",
    "quietly",
    "across",
    "beyond",
    "years",
    "mountain",
    "cafe\u{301}",
];

/// A file that removes itself.
struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Self {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("penta-books-bench-{nanos}"));
        fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        drop(fs::remove_dir_all(&self.0));
    }
}

/// A fixed sequence of numbers, so the same text is generated every time.
struct Sequence(u64);

impl Sequence {
    fn next(&mut self) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 33) as usize
    }
}

/// The body of one chapter of `words` words, in paragraphs of 100.
fn chapter(random: &mut Sequence, number: usize, words: usize) -> String {
    let mut body = format!("<h1>Chapter {number}</h1>");
    for word in 0..words {
        if word % 100 == 0 {
            body.push_str("<p>");
        }
        body.push_str(VOCABULARY[random.next() % VOCABULARY.len()]);
        body.push_str(if word % 100 == 99 { ".</p>" } else { " " });
    }
    if !words.is_multiple_of(100) {
        body.push_str("</p>");
    }
    body
}

/// The bytes of a large EPUB, deterministic.
fn large_epub() -> Vec<u8> {
    let mut random = Sequence(0x9E37_79B9_7F4A_7C15);
    let chapters: Vec<String> = (0..CHAPTERS)
        .map(|n| chapter(&mut random, n, WORDS))
        .collect();
    let bodies: Vec<&str> = chapters.iter().map(String::as_str).collect();
    Fixture::new("<dc:title>Large</dc:title><dc:creator>Author</dc:creator>")
        .chapters(&bodies)
        .deflated()
        .bytes()
}

/// The shortest of `RUNS` runs of `run`, which gets what `setup` made for it,
/// outside the time.
fn best<S>(setup: impl Fn() -> S, run: impl Fn(S)) -> Duration {
    (0..RUNS)
        .map(|_| {
            let input = setup();
            let start = Instant::now();
            run(input);
            start.elapsed()
        })
        .min()
        .unwrap()
}

fn open(path: &Path) -> Epub {
    Epub::open(path).unwrap()
}

#[test]
#[ignore = "measurement; run in release, see docs/performance-benchmarks.md"]
fn an_epub_is_opened_read_and_searched() {
    let scratch = Scratch::new();
    let path = scratch.0.join("large.epub");
    let bytes = large_epub();
    fs::write(&path, &bytes).unwrap();
    let characters = open(&path).characters();
    println!(
        "EPUB of {CHAPTERS} chapters, {:.1} MB, {:.1} MB of text:",
        bytes.len() as f64 / 1e6,
        characters.iter().sum::<u64>() as f64 / 1e6
    );

    let opened = best(|| (), |()| drop(open(&path)));
    println!("  open (best of {RUNS}): {opened:?}");

    let read = best(
        || open(&path),
        |epub| {
            for chapter in 0..CHAPTERS {
                assert!(epub.text(chapter).is_some());
            }
        },
    );
    println!("  read the text of every chapter (best of {RUNS}): {read:?}");

    let found = std::cell::Cell::new(0);
    let searched = best(
        || {
            let epub = open(&path).with_characters(characters.clone());
            Arc::new(BookText::epub(Arc::new(epub)))
        },
        |text| {
            let query = Query {
                text: "CAFÉ".to_owned(),
                case_sensitive: false,
                word_match: WordMatch::FullWord,
            };
            let search = text.search(query, Arc::new(TableOfContents::new(Vec::new())));
            let mut count = 0;
            while let Some(matches) = search.next() {
                count += matches.len();
            }
            found.set(count);
        },
    );
    println!(
        "  Book Search for the whole word \"CAFÉ\", {} matches (best of {RUNS}): {searched:?}",
        found.get()
    );
    assert!(
        found.get() > 0,
        "the search finds nothing: the text is wrong"
    );
}

#[test]
#[ignore = "measurement; run in release, see docs/performance-benchmarks.md"]
fn a_library_of_500_books_is_listed() {
    let scratch = Scratch::new();
    let sources = scratch.0.join("sources");
    fs::create_dir_all(&sources).unwrap();
    let root = scratch.0.join("library");
    let reader: &dyn PdfReader = &one_page;
    let library = Library::open(&root).unwrap();
    let mut random = Sequence(42);
    for i in 0..BOOKS {
        let title = format!(
            "<dc:title>Book {i}</dc:title><dc:creator>Author {}</dc:creator>",
            i % 50
        );
        let bytes = Fixture::new(&title)
            .chapters(&[&chapter(&mut random, i, 300)])
            .deflated()
            .bytes();
        let source = sources.join(format!("book-{i}.epub"));
        fs::write(&source, bytes).unwrap();
        library.import(&source, reader, |_, _| {}).unwrap();
    }
    drop(library);

    let sort = Sort {
        key: SortKey::Title,
        reversed: false,
    };
    let listed = std::cell::Cell::new(0);
    let best = best(
        || Library::open(&root).unwrap(),
        |library| listed.set(library.listing(sort).unwrap().0.len()),
    );
    println!("library of {BOOKS} EPUBs, opened and listed (best of {RUNS}): {best:?}");
    assert_eq!(listed.get(), BOOKS);
}
