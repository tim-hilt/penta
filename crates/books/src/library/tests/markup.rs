use super::*;

fn anchor() -> Anchor {
    Anchor::Pdf(vec![
        PageRects {
            page_index: 2,
            rects: vec![Rect {
                x: 72.0,
                y: 700.5,
                width: 200.0,
                height: 12.0,
            }],
        },
        PageRects {
            page_index: 3,
            rects: vec![
                Rect {
                    x: 72.0,
                    y: 720.0,
                    width: 100.0,
                    height: 12.0,
                },
                Rect {
                    x: 72.0,
                    y: 706.0,
                    width: 40.0,
                    height: 12.0,
                },
            ],
        },
    ])
}

fn epub_anchor(start: (u32, u64), end: (u32, u64)) -> Anchor {
    let position = |(spine_index, offset)| EpubPosition {
        spine_index,
        offset,
    };
    Anchor::Epub {
        start: position(start),
        end: position(end),
    }
}

/// An imported EPUB whose chapters read "Call me Ishmael. 😀 Ishmael" and
/// "Some years ago", in a Library of its own.
fn moby(scratch: &Scratch) -> (Library, Book) {
    let library = scratch.library();
    let book = Fixture::new("").chapters(&[
        "<p>Call me Ishmael.</p><p> \u{1F600} Ishmael</p>",
        "<p>Some years ago</p>",
    ]);
    let book = import_new(&library, &scratch.file("moby.epub", &book.bytes()));
    (library, book)
}

#[test]
fn an_epub_highlight_is_stored_with_its_positions_and_quoted_text_and_survives_reopening() {
    let scratch = Scratch::new();
    let (library, book) = moby(&scratch);

    let added = library
        .add_highlight(
            &book.id,
            epub_anchor((0, 8), (1, 4)),
            "Ishmael. \u{1F600} Ishmael\nSome",
            YELLOW,
            7,
        )
        .unwrap()
        .unwrap();
    library
        .set_highlight_comment(&book.id, &added.id, "whale")
        .unwrap();

    let reopened = scratch.library();
    let stored = reopened.markup(&book.id).unwrap().highlights;
    assert_eq!(stored.len(), 1);
    assert_eq!(stored[0].anchor, epub_anchor((0, 8), (1, 4)));
    assert_eq!(stored[0].quoted_text, "Ishmael. \u{1F600} Ishmael\nSome");
    assert_eq!(stored[0].comment.as_deref(), Some("whale"));
    assert_eq!(stored[0].created, 7);
}

#[test]
fn overlapping_epub_highlights_stay_separate() {
    let scratch = Scratch::new();
    let (library, book) = moby(&scratch);
    let add = |start, end, quoted: &str| {
        library
            .add_highlight(&book.id, epub_anchor(start, end), quoted, YELLOW, 1)
            .unwrap()
            .unwrap()
    };
    let (first, second) = (
        add((0, 0), (0, 7), "Call me"),
        add((0, 5), (0, 15), "e Ishmael"),
    );

    library.remove_highlight(&book.id, &first.id).unwrap();

    let left = library.markup(&book.id).unwrap().highlights;
    assert_eq!(left, vec![second]);
}

/// Where EPUB `book` of `library` says the passage `quoted` really is.
fn relocated(library: &Library, book: &Book, anchor: Anchor, quoted: &str) -> Option<Anchor> {
    let Anchor::Epub { start, end } = anchor else {
        panic!("an EPUB anchor");
    };
    let (start, end) = library
        .open_epub(&book.id)
        .unwrap()
        .unwrap()
        .relocate(start, end, quoted)?;
    Some(Anchor::Epub { start, end })
}

#[test]
fn an_epub_highlight_that_still_matches_its_text_stays_where_it_is() {
    let scratch = Scratch::new();
    let (library, book) = moby(&scratch);
    let anchor = epub_anchor((0, 8), (1, 4));
    let quoted = "Ishmael. \u{1F600} Ishmael\nSome";

    assert_eq!(
        relocated(&library, &book, anchor.clone(), quoted),
        Some(anchor)
    );
}

#[test]
fn an_epub_highlight_whose_offsets_no_longer_match_is_found_by_its_quoted_text() {
    let scratch = Scratch::new();
    let (library, book) = moby(&scratch);
    let found = |anchor, quoted| relocated(&library, &book, anchor, quoted);

    // Within one spine item, in UTF-16 offsets (the emoji counts two).
    assert_eq!(
        found(epub_anchor((0, 0), (0, 3)), "Ishmael."),
        Some(epub_anchor((0, 8), (0, 16)))
    );
    // Across spine items.
    assert_eq!(
        found(epub_anchor((1, 99), (1, 99)), "Ishmael\nSome"),
        Some(epub_anchor((0, 20), (1, 4)))
    );
    // Of several occurrences, the one nearest to where it was.
    assert_eq!(
        found(epub_anchor((0, 17), (0, 24)), "Ishmael"),
        Some(epub_anchor((0, 20), (0, 27)))
    );
    assert_eq!(
        found(epub_anchor((0, 1), (0, 8)), "Ishmael"),
        Some(epub_anchor((0, 8), (0, 15)))
    );
}

#[test]
fn an_epub_highlight_whose_text_is_nowhere_is_not_found() {
    let scratch = Scratch::new();
    let (library, book) = moby(&scratch);

    assert_eq!(
        relocated(&library, &book, epub_anchor((0, 8), (0, 15)), "Queequeg"),
        None
    );
    assert_eq!(
        relocated(&library, &book, epub_anchor((0, 8), (0, 15)), ""),
        None
    );
}

const YELLOW: Rgb = Rgb {
    r: 255,
    g: 235,
    b: 60,
};

pub(super) fn highlight(library: &Library, id: &str, quoted_text: &str, created: u64) -> Highlight {
    library
        .add_highlight(id, anchor(), quoted_text, YELLOW, created)
        .unwrap()
        .unwrap()
}

#[test]
fn a_book_without_markup_has_no_highlights() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let book = import_new(&library, &scratch.file("a.pdf", PDF));
    assert_eq!(library.markup(&book.id).unwrap(), Markup::default());
}

#[test]
fn an_added_highlight_is_in_the_markup_and_survives_reopening_the_library() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let book = import_new(&library, &scratch.file("a.pdf", PDF));

    let added = highlight(&library, &book.id, "the passage", 1_000);

    assert_eq!(added.anchor, anchor());
    assert_eq!(added.quoted_text, "the passage");
    assert_eq!(added.color, YELLOW);
    assert_eq!(added.created, 1_000);
    let expected = Markup {
        highlights: vec![added],
        ..Markup::default()
    };
    assert_eq!(library.markup(&book.id).unwrap(), expected);
    drop(library);
    assert_eq!(scratch.library().markup(&book.id).unwrap(), expected);
}

#[test]
fn every_highlight_gets_its_own_id_and_the_markup_lists_them_oldest_first() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let book = import_new(&library, &scratch.file("a.pdf", PDF));

    let later = highlight(&library, &book.id, "later", 2_000);
    let earlier = highlight(&library, &book.id, "earlier", 1_000);

    assert_ne!(earlier.id, later.id);
    assert_eq!(
        library.markup(&book.id).unwrap().highlights,
        vec![earlier, later]
    );
}

#[test]
fn markup_and_reading_progress_are_kept_side_by_side() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let book = import_new(&library, &scratch.file("a.pdf", PDF));

    library
        .save_progress(&book.id, &progress(7, 1_000), by_date())
        .unwrap();
    highlight(&library, &book.id, "the passage", 1_000);
    library
        .save_progress(&book.id, &progress(8, 2_000), by_date())
        .unwrap();

    assert_eq!(
        listed_progress(&library, &book.id),
        Some(progress(8, 2_000))
    );
    assert_eq!(library.markup(&book.id).unwrap().highlights.len(), 1);
}

#[test]
fn delete_takes_the_markup_along() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let source = scratch.file("a.pdf", PDF);
    let book = import_new(&library, &source);
    highlight(&library, &book.id, "the passage", 1_000);

    library.delete(&book.id).unwrap();
    import_new(&library, &source);

    assert_eq!(library.markup(&book.id).unwrap(), Markup::default());
}

const GREEN: Rgb = Rgb { r: 0, g: 200, b: 0 };

#[test]
fn a_recolored_highlight_keeps_its_color_after_reopening_the_library() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let book = import_new(&library, &scratch.file("a.pdf", PDF));
    let first = highlight(&library, &book.id, "first", 1_000);
    let second = highlight(&library, &book.id, "second", 2_000);

    library
        .set_highlight_color(&book.id, &first.id, GREEN)
        .unwrap();

    let expected = vec![
        Highlight {
            color: GREEN,
            ..first
        },
        second,
    ];
    assert_eq!(library.markup(&book.id).unwrap().highlights, expected);
    let reopened = scratch.library();
    assert_eq!(reopened.markup(&book.id).unwrap().highlights, expected);
}

#[test]
fn a_comment_survives_reopening_the_library_and_emptying_it_removes_it() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let book = import_new(&library, &scratch.file("a.pdf", PDF));
    let added = highlight(&library, &book.id, "first", 1_000);

    library
        .set_highlight_comment(&book.id, &added.id, "my thought")
        .unwrap();

    let reopened = scratch.library();
    let markup = reopened.markup(&book.id).unwrap();
    assert_eq!(markup.highlights[0].comment.as_deref(), Some("my thought"));

    reopened
        .set_highlight_comment(&book.id, &added.id, "")
        .unwrap();
    assert_eq!(
        scratch.library().markup(&book.id).unwrap().highlights,
        vec![added]
    );
}

#[test]
fn removing_a_highlight_removes_its_comment() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let book = import_new(&library, &scratch.file("a.pdf", PDF));
    let added = highlight(&library, &book.id, "first", 1_000);
    library
        .set_highlight_comment(&book.id, &added.id, "x")
        .unwrap();

    library.remove_highlight(&book.id, &added.id).unwrap();

    assert_eq!(library.markup(&book.id).unwrap(), Markup::default());
}

#[test]
fn a_removed_highlight_is_gone_after_reopening_the_library() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let book = import_new(&library, &scratch.file("a.pdf", PDF));
    let first = highlight(&library, &book.id, "first", 1_000);
    let second = highlight(&library, &book.id, "second", 2_000);

    library.remove_highlight(&book.id, &first.id).unwrap();

    let reopened = scratch.library();
    assert_eq!(reopened.markup(&book.id).unwrap().highlights, vec![second]);
}

fn pdf_spot(page_index: u32, x: f64, y: f64) -> Place {
    Place::Pdf { page_index, x, y }
}

#[test]
fn a_page_comment_survives_reopening_the_library_and_emptying_it_removes_it() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let book = import_new(&library, &scratch.file("a.pdf", PDF));

    let added = library
        .add_page_comment(&book.id, pdf_spot(4, 100.5, 200.5), 1_000)
        .unwrap()
        .unwrap();
    assert_eq!(library.markup(&book.id).unwrap(), Markup::default());
    library
        .set_page_comment_text(&book.id, &added.id, "my thought")
        .unwrap();

    let reopened = scratch.library();
    let expected = PageComment {
        text: "my thought".to_owned(),
        ..added.clone()
    };
    assert_eq!(
        reopened.markup(&book.id).unwrap().page_comments,
        vec![expected]
    );
    assert_eq!(added.place, pdf_spot(4, 100.5, 200.5));
    assert_eq!(added.created, 1_000);

    reopened
        .set_page_comment_text(&book.id, &added.id, "")
        .unwrap();
    assert_eq!(
        scratch.library().markup(&book.id).unwrap(),
        Markup::default()
    );
}

#[test]
fn an_epub_page_comment_is_stored_with_its_spot_and_survives_reopening() {
    let scratch = Scratch::new();
    let (library, book) = moby(&scratch);
    let spot = Place::Epub {
        spine_index: 1,
        offset: 5,
    };

    let added = library
        .add_page_comment(&book.id, spot, 1_000)
        .unwrap()
        .unwrap();
    assert_eq!(added.place, spot);
    library
        .set_page_comment_text(&book.id, &added.id, "years")
        .unwrap();

    let expected = PageComment {
        text: "years".to_owned(),
        ..added
    };
    assert_eq!(
        scratch.library().markup(&book.id).unwrap().page_comments,
        vec![expected]
    );
}

#[test]
fn a_removed_page_comment_is_gone_after_reopening_the_library() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let book = import_new(&library, &scratch.file("a.pdf", PDF));
    let first = library
        .add_page_comment(&book.id, pdf_spot(0, 1.0, 2.0), 1)
        .unwrap()
        .unwrap();
    let second = library
        .add_page_comment(&book.id, pdf_spot(1, 3.0, 4.0), 2)
        .unwrap()
        .unwrap();
    for comment in [&first, &second] {
        library
            .set_page_comment_text(&book.id, &comment.id, "x")
            .unwrap();
    }

    library.remove_page_comment(&book.id, &first.id).unwrap();

    let ids: Vec<_> = scratch
        .library()
        .markup(&book.id)
        .unwrap()
        .page_comments
        .into_iter()
        .map(|n| n.id)
        .collect();
    assert_eq!(ids, [second.id]);
}

#[test]
fn changing_or_removing_an_unknown_page_comment_does_nothing() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let book = import_new(&library, &scratch.file("a.pdf", PDF));
    let added = library
        .add_page_comment(&book.id, pdf_spot(0, 1.0, 2.0), 1)
        .unwrap()
        .unwrap();
    library
        .set_page_comment_text(&book.id, &added.id, "x")
        .unwrap();

    library
        .set_page_comment_text(&book.id, "nope", "y")
        .unwrap();
    library.remove_page_comment(&book.id, "nope").unwrap();

    assert_eq!(library.markup(&book.id).unwrap().page_comments.len(), 1);
}

#[test]
fn delete_takes_page_comments_along() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let book = import_new(&library, &scratch.file("a.pdf", PDF));
    let added = library
        .add_page_comment(&book.id, pdf_spot(0, 1.0, 2.0), 1)
        .unwrap()
        .unwrap();
    library
        .set_page_comment_text(&book.id, &added.id, "x")
        .unwrap();

    library.delete(&book.id).unwrap();

    assert_eq!(library.markup(&book.id).unwrap(), Markup::default());
}

#[test]
fn changing_or_removing_an_unknown_highlight_does_nothing() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let book = import_new(&library, &scratch.file("a.pdf", PDF));
    let added = highlight(&library, &book.id, "first", 1_000);

    library
        .set_highlight_color(&book.id, "nope", GREEN)
        .unwrap();
    library
        .set_highlight_comment(&book.id, "nope", "x")
        .unwrap();
    library.remove_highlight(&book.id, "nope").unwrap();

    assert_eq!(library.markup(&book.id).unwrap().highlights, vec![added]);
}

#[test]
fn editing_highlights_of_a_book_that_is_not_there_does_nothing() {
    let scratch = Scratch::new();
    let library = scratch.library();
    library.set_highlight_color(NO_BOOK, "a", GREEN).unwrap();
    library.set_highlight_comment(NO_BOOK, "a", "x").unwrap();
    library.remove_highlight(NO_BOOK, "a").unwrap();
    assert!(!library.folder.state_file(NO_BOOK).exists());
}

#[test]
fn editing_highlights_refuses_an_id_that_points_outside_the_library() {
    let scratch = Scratch::new();
    let library = scratch.library();
    for id in ["../x", "/tmp", "", ".staging"] {
        let err = library.set_highlight_color(id, "a", GREEN).unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::InvalidInput, "{id:?}");
        let err = library.set_highlight_comment(id, "a", "x").unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::InvalidInput, "{id:?}");
        let err = library.remove_highlight(id, "a").unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::InvalidInput, "{id:?}");
    }
}

#[test]
fn highlighting_in_a_book_that_is_not_there_adds_nothing() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let added = library
        .add_highlight(NO_BOOK, anchor(), "x", YELLOW, 1)
        .unwrap();
    assert_eq!(added, None);
    assert_eq!(library.markup(NO_BOOK).unwrap(), Markup::default());
    assert!(!library.folder.state_file(NO_BOOK).exists());
}

#[test]
fn adding_a_page_comment_to_a_deleted_book_adds_nothing() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let book = import_new(&library, &scratch.file("a.pdf", PDF));
    library.delete(&book.id).unwrap();

    let added = library
        .add_page_comment(&book.id, pdf_spot(0, 1.0, 2.0), 1)
        .unwrap();

    assert_eq!(added, None);
    assert!(!library.folder.state_file(&book.id).exists());
    assert!(!library.folder.details(&book.id).exists());
}

#[test]
fn markup_refuses_an_id_that_points_outside_the_library() {
    let scratch = Scratch::new();
    let library = scratch.library();
    for id in ["../x", "/tmp", "", ".staging"] {
        let err = library.markup(id).unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::InvalidInput, "{id:?}");
        let err = library
            .add_highlight(id, anchor(), "x", YELLOW, 1)
            .unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::InvalidInput, "{id:?}");
    }
}

#[test]
fn a_corrupt_state_makes_its_file_a_new_book_without_markup() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let book = import_new(&library, &scratch.file("a.pdf", PDF));
    highlight(&library, &book.id, "the passage", 1_000);
    fs::write(state_path(&library, &book), b"garbage").unwrap();

    let listed = library.books().unwrap();

    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].path, book.path);
    assert_ne!(listed[0].id, book.id);
    assert_eq!(library.markup(&book.id).unwrap(), Markup::default());
    assert_eq!(library.markup(&listed[0].id).unwrap(), Markup::default());
}
