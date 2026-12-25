//! The names of Drawings: which there are, the files they belong to, and which one a new Drawing
//! gets. The files Sync between Devices by name, so every client and Sync itself ask here.

use std::collections::HashSet;

/// Ends the name of a Drawing's file.
pub const EXTENSION: &str = ".excalidraw";
/// Ends the name of any PNG; an Image File is one.
const PNG: &str = ".png";

/// The file of the Drawing `name`, `<name>.excalidraw`; none for a name no Drawing can have: an
/// empty one, one that is a path, or one of a hidden file.
pub fn file_name(name: &str) -> Option<String> {
    is_valid(name).then(|| format!("{name}{EXTENSION}"))
}

/// The Drawing whose file in the Drawings folder is `file`; none for any other file.
pub fn of_file(file: &str) -> Option<&str> {
    file.strip_suffix(EXTENSION).filter(|name| is_valid(name))
}

fn is_valid(name: &str) -> bool {
    !name.is_empty() && !name.contains('/') && !name.starts_with('.')
}

/// What an Image File of the Drawing `name` is called: `<name>.excalidraw.png`.
pub fn image_file_name(name: &str) -> String {
    format!("{name}{EXTENSION}{PNG}")
}

/// Whether a file outside the app is written as an Image File, by its name: any PNG.
pub fn is_image_file(file: &str) -> bool {
    without_suffix(file, PNG).is_some()
}

/// The name for a Drawing made from `file`, a Disk File or Image File: without what tells its kind.
pub fn from_outside_file(file: &str) -> &str {
    let stem = without_suffix(file, PNG).unwrap_or(file);
    without_suffix(stem, EXTENSION).unwrap_or(stem)
}

/// `file` without the ASCII `suffix`, in any case; none if it doesn't end in it.
fn without_suffix<'a>(file: &'a str, suffix: &str) -> Option<&'a str> {
    let (stem, end) = file.split_at_checked(file.len().checked_sub(suffix.len())?)?;
    end.eq_ignore_ascii_case(suffix).then_some(stem)
}

/// The name of a Drawing made without one at this local time: `Untitled 2026-11-03 19.27.31`,
/// without colons, which Finder shows as slashes.
pub fn untitled(year: u32, month: u32, day: u32, hour: u32, minute: u32, second: u32) -> String {
    format!("Untitled {year:04}-{month:02}-{day:02} {hour:02}.{minute:02}.{second:02}")
}

/// The name for a copy of the Drawing `name`.
pub fn of_copy(name: &str) -> String {
    format!("{name} copy")
}

/// `wanted`, or the first of "<wanted> 2", "<wanted> 3", … that isn't `taken`. Names that differ
/// only in case are one: most Macs keep them in one file, and Sync brings every name to every Device.
pub fn free<'a>(wanted: &str, taken: impl IntoIterator<Item = &'a str>) -> String {
    let taken: HashSet<_> = taken.into_iter().map(str::to_lowercase).collect();
    let mut name = wanted.to_owned();
    let mut number = 2;
    while taken.contains(&name.to_lowercase()) {
        name = format!("{wanted} {number}");
        number += 1;
    }
    name
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_drawing_is_the_file_of_its_name() {
        assert_eq!(file_name("Sketch").unwrap(), "Sketch.excalidraw");
        assert_eq!(of_file("Sketch.excalidraw"), Some("Sketch"));
        assert_eq!(of_file("v1.2.excalidraw"), Some("v1.2"));
        for other in ["Sketch.png", "Sketch", "Sketch.excalidraw.png"] {
            assert_eq!(of_file(other), None, "{other}");
        }
    }

    #[test]
    fn names_that_are_empty_leave_the_folder_or_hide_the_file_are_none() {
        for name in ["", "a/b", "../escape", ".hidden"] {
            assert_eq!(file_name(name), None, "{name}");
            assert_eq!(of_file(&format!("{name}.excalidraw")), None, "{name}");
        }
    }

    #[test]
    fn a_file_from_outside_gives_its_name_without_the_suffix_in_any_case() {
        for (file, name) in [
            ("arch.excalidraw", "arch"),
            ("arch.excalidraw.png", "arch"),
            ("arch.png", "arch"),
            ("Arch.Excalidraw.PNG", "Arch"),
            ("v1.2.EXCALIDRAW", "v1.2"),
            ("notes.json", "notes.json"),
            ("ä", "ä"),
        ] {
            assert_eq!(from_outside_file(file), name, "{file}");
        }
    }

    #[test]
    fn a_png_is_written_as_an_image_file() {
        assert_eq!(image_file_name("arch"), "arch.excalidraw.png");
        assert!(is_image_file(&image_file_name("arch")));
        assert!(is_image_file("photo.PNG"));
        assert!(!is_image_file("arch.excalidraw"));
        assert!(!is_image_file("png"));
    }

    #[test]
    fn a_new_drawing_is_named_after_its_date_and_time() {
        assert_eq!(
            untitled(2026, 1, 3, 9, 7, 5),
            "Untitled 2026-01-03 09.07.05"
        );
    }

    #[test]
    fn a_name_that_is_free_stays_and_a_taken_one_gets_the_first_free_number() {
        assert_eq!(free("Sketch", ["Other"]), "Sketch");
        assert_eq!(free("Sketch", ["Sketch"]), "Sketch 2");
        let taken = ["Sketch", "Sketch 2", "Sketch 4"];
        assert_eq!(free("Sketch", taken), "Sketch 3");
        assert_eq!(free(&of_copy("Sketch"), ["Sketch copy"]), "Sketch copy 2");
    }

    #[test]
    fn names_that_differ_only_in_case_are_the_same() {
        assert_eq!(free("sketch", ["Sketch", "SKETCH 2"]), "sketch 3");
        assert_eq!(free("ÜBER", ["über"]), "ÜBER 2");
    }
}
