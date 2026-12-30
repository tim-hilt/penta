//! The pictures surface of the web app (`interface/pictures.bind`), mirroring the
//! Apple one in `crates/bindings`. The rules live in `penta_base::pictures` and,
//! for a Drawing's images, in `penta_drawing::import_image`.

use penta_base::pictures;
use penta_drawing::ImageImport;

/// How to make the file of an image to insert; the parallel lists are the attempts.
pub struct ImageImportPlan {
    pub mime_type: String,
    pub long_sides: Vec<u32>,
    pub qualities: Vec<f64>,
    pub max_size: f64,
}

pub fn header_length() -> u32 {
    pictures::HEADER as u32
}

pub fn mime_type(header: &[u8]) -> Option<String> {
    pictures::mime_type(header).map(str::to_owned)
}

pub fn import_image(header: &[u8], size: f64, width: u32, height: u32) -> ImageImportPlan {
    match penta_drawing::import_image(header, size as u64, (width, height), None) {
        ImageImport::AsIs { mime_type } => ImageImportPlan {
            mime_type,
            long_sides: Vec::new(),
            qualities: Vec::new(),
            max_size: size,
        },
        ImageImport::Encoded {
            mime_type,
            attempts,
            max_size,
        } => ImageImportPlan {
            mime_type,
            long_sides: attempts.iter().map(|a| a.long_side).collect(),
            qualities: attempts.iter().map(|a| a.quality).collect(),
            max_size: max_size as f64,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PNG: &[u8] = b"\x89PNG\r\n\x1a\n";

    #[test]
    fn the_header_is_what_the_rules_need() {
        assert_eq!(header_length() as usize, pictures::HEADER);
    }

    #[test]
    fn only_the_pictures_every_browser_reads_have_a_mime_type() {
        assert_eq!(mime_type(PNG).as_deref(), Some("image/png"));
        assert_eq!(mime_type(b"not a picture"), None);
    }

    #[test]
    fn a_picture_that_needs_no_encoding_has_no_attempts() {
        let plan = import_image(PNG, 100.0, 10, 10);
        assert_eq!(plan.mime_type, "image/png");
        assert!(plan.long_sides.is_empty() && plan.qualities.is_empty());
        assert_eq!(plan.max_size, 100.0);
    }

    #[test]
    fn the_attempts_are_two_lists_of_the_same_length() {
        let plan = import_image(PNG, 100_000_000.0, 8000, 6000);
        assert!(!plan.long_sides.is_empty());
        assert_eq!(plan.long_sides.len(), plan.qualities.len());
    }
}
