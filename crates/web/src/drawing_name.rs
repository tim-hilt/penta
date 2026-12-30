//! The names of Drawings (`interface/drawing_name.bind`), see
//! [`penta_drawing::name`], mirroring `crates/bindings/src/drawing_name.rs`. What
//! it gives back borrowed or as an `Option` of it, the bindings own.

use penta_drawing::name;

pub fn names(files: Vec<&str>) -> Vec<Option<String>> {
    let names = files.into_iter().map(name::of_file);
    names.map(|name| name.map(str::to_owned)).collect()
}

pub fn from_file(file: &str) -> String {
    name::from_outside_file(file).to_owned()
}

pub fn free(wanted: &str, taken: Vec<&str>) -> String {
    name::free(wanted, taken)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_names_of_files_keep_their_order_and_none_for_what_is_no_drawing() {
        assert_eq!(
            names(vec!["a.excalidraw", "b.txt"]),
            [Some("a".to_owned()), None]
        );
    }

    #[test]
    fn a_name_from_a_file_is_owned() {
        assert_eq!(
            from_file("Sketch.excalidraw"),
            name::from_outside_file("Sketch.excalidraw")
        );
    }

    #[test]
    fn a_free_name_skips_the_taken_ones_whatever_the_case() {
        assert_eq!(free("Sketch", vec!["sketch"]), "Sketch 2");
    }
}
