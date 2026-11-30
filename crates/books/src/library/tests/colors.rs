use super::*;

#[test]
fn the_highlight_colors_are_the_six_built_in_ones_yellow_first() {
    let scratch = Scratch::new();
    let names: Vec<_> = scratch
        .library()
        .highlight_colors()
        .colors
        .into_iter()
        .map(|c| c.id)
        .collect();
    assert_eq!(names, ["Yellow", "Green", "Blue", "Pink", "Purple", "Red"]);
}

#[test]
fn the_default_highlight_color_is_yellow_until_set() {
    let scratch = Scratch::new();
    let library = scratch.library();
    assert_eq!(library.highlight_colors().default_color.id, "Yellow");
}

#[test]
fn the_default_highlight_color_survives_reopening_the_library() {
    let scratch = Scratch::new();
    let library = scratch.library();

    library.set_default_highlight_color("Purple").unwrap();
    assert_eq!(library.highlight_colors().default_color.id, "Purple");
    drop(library);

    let library = scratch.library();
    let HighlightColors {
        colors,
        default_color: purple,
    } = library.highlight_colors();
    assert_eq!(purple.id, "Purple");
    assert_eq!(purple, colors[4]);
    library.set_default_highlight_color("Yellow").unwrap();
    assert_eq!(
        scratch.library().highlight_colors().default_color.id,
        "Yellow"
    );
}

#[test]
fn setting_an_unknown_default_highlight_color_is_invalid_input() {
    let scratch = Scratch::new();
    let library = scratch.library();
    library.set_default_highlight_color("Green").unwrap();

    let err = library.set_default_highlight_color("Teal").unwrap_err();

    assert_eq!(err.kind(), io::ErrorKind::InvalidInput);
    assert_eq!(library.highlight_colors().default_color.id, "Green");
}

const TEAL: Rgb = Rgb {
    r: 0,
    g: 128,
    b: 128,
};

#[test]
fn a_custom_color_is_listed_after_the_built_in_ones_and_survives_reopening() {
    let scratch = Scratch::new();
    let library = scratch.library();

    let teal = library.add_custom_color(TEAL, 100).unwrap();
    let brown = library
        .add_custom_color(
            Rgb {
                r: 150,
                g: 75,
                b: 0,
            },
            200,
        )
        .unwrap();

    assert!(teal.is_custom && teal.rgb == TEAL);
    drop(library);
    assert_eq!(
        scratch.library().highlight_colors().colors[6..],
        [teal, brown]
    );
}

#[test]
fn there_is_no_limit_to_custom_colors() {
    let scratch = Scratch::new();
    let library = scratch.library();
    for n in 0..50 {
        library
            .add_custom_color(Rgb { r: n, g: 0, b: 0 }, 1)
            .unwrap();
    }
    assert_eq!(library.highlight_colors().colors.len(), 6 + 50);
}

#[test]
fn a_custom_color_can_be_the_default_highlight_color_and_survives_reopening() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let teal = library.add_custom_color(TEAL, 100).unwrap();

    library.set_default_highlight_color(&teal.id).unwrap();

    assert_eq!(scratch.library().highlight_colors().default_color, teal);
}

#[test]
fn removing_a_custom_color_makes_yellow_the_default_again() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let teal = library.add_custom_color(TEAL, 100).unwrap();
    library.set_default_highlight_color(&teal.id).unwrap();

    library.remove_custom_color(&teal.id).unwrap();

    let after = library.highlight_colors();
    assert_eq!(after.colors.len(), 6);
    assert_eq!(after.default_color.id, "Yellow");
    let err = library.set_default_highlight_color(&teal.id).unwrap_err();
    assert_eq!(err.kind(), io::ErrorKind::InvalidInput);
}

#[test]
fn built_in_colors_cannot_be_removed() {
    let scratch = Scratch::new();
    let library = scratch.library();

    library.remove_custom_color("Yellow").unwrap();

    assert_eq!(library.highlight_colors().colors.len(), 6);
    assert_eq!(library.highlight_colors().colors[0].id, "Yellow");
}

#[test]
fn a_highlight_keeps_its_color_when_the_custom_color_is_removed() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let book = import_new(&library, &scratch.file("a.pdf", PDF));
    let teal = library.add_custom_color(TEAL, 100).unwrap();
    let added = library
        .add_highlight(&book.id, Anchor::Pdf(vec![]), "x", teal.rgb, 1)
        .unwrap()
        .unwrap();

    library.remove_custom_color(&teal.id).unwrap();

    assert_eq!(library.markup(&book.id).unwrap().highlights, vec![added]);
}

#[test]
fn corrupt_preferences_read_as_yellow_and_are_replaced_by_the_next_choice() {
    let scratch = Scratch::new();
    let library = scratch.library();
    fs::create_dir_all(scratch.0.join("Colors")).unwrap();
    fs::write(library.folder.colors(), b"garbage").unwrap();
    let corrupt = library.highlight_colors();
    assert_eq!(corrupt.default_color.id, "Yellow");
    assert_eq!(corrupt.colors.len(), 6);

    library.set_default_highlight_color("Red").unwrap();

    assert_eq!(library.highlight_colors().default_color.id, "Red");
}

#[test]
fn old_preferences_in_the_books_folder_move_to_the_shared_file() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let old = r#"{"custom_colors":{"0000000000001-x":32896},"default_color":"Green"}"#;
    let legacy = scratch.0.join("library/.state/preferences.json");
    fs::write(&legacy, old).unwrap();

    let reopened = scratch.library();

    assert!(!legacy.exists());
    let colors = reopened.highlight_colors();
    assert_eq!(colors.default_color.id, "Green");
    assert_eq!(colors.colors[6].id, "0000000000001-x");
    let shared = fs::read_to_string(scratch.0.join("Colors/colors.json")).unwrap();
    assert!(shared.contains("0000000000001-x"));

    // Sync may bring the old file after the move: the next listing takes it.
    fs::write(
        &legacy,
        r#"{"custom_colors":{"0000000000002-y":255},"default_color":null}"#,
    )
    .unwrap();
    library.books().unwrap();
    assert!(!legacy.exists());
    assert_eq!(library.highlight_colors().colors.len(), 8);
}

#[test]
fn the_highlight_colors_and_the_default_come_together() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let teal = library.add_custom_color(TEAL, 100).unwrap();
    library.set_default_highlight_color(&teal.id).unwrap();

    let both = library.highlight_colors();
    assert_eq!(both.colors.len(), 7);
    assert_eq!(both.colors[6], teal);
    assert_eq!(both.default_color, teal);

    library.remove_custom_color(&teal.id).unwrap();
    let both = library.highlight_colors();
    assert_eq!(both.colors.len(), 6);
    assert_eq!(both.default_color.id, "Yellow");
}

#[test]
fn preferences_are_a_file_beside_the_context_folders_and_no_book() {
    let scratch = Scratch::new();
    let library = scratch.library();
    let book = import_new(&library, &scratch.file("a.pdf", PDF));

    library.set_default_highlight_color("Blue").unwrap();

    assert!(scratch.0.join("Colors/colors.json").is_file());
    assert!(!scratch.0.join("library/.state/preferences.json").exists());
    assert_eq!(library.books().unwrap(), vec![book]);
    assert_eq!(
        fs::read_dir(scratch.0.join("library/.staging"))
            .unwrap()
            .count(),
        0
    );
}
