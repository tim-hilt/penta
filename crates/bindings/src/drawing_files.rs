//! The Drawing files surface (`interface/drawing_files.bind`): Drawing files, Image Files, Disk
//! Files, Item IDs and importing images. The rules live in `penta-drawing`; this adapts the
//! few functions whose signatures the interface format can't state as they are.

use penta_base::item_id::ItemId;
use penta_drawing::{ImageImport, item_id};

use crate::LoadError;

/// Whether `a` and `b` are one Drawing; bytes that are no Drawing are no Drawing's.
pub fn are_same_drawing(a: &[u8], b: &[u8]) -> bool {
    penta_drawing::are_same_drawing(a, b).unwrap_or(false)
}

pub fn item_id(bytes: &[u8]) -> Option<String> {
    item_id::of(bytes).map(|id| id.to_string())
}

pub fn with_item_id(bytes: &[u8], id: &str) -> Result<Vec<u8>, LoadError> {
    let invalid = |message: String| LoadError::Invalid { message };
    let id = ItemId::parse(id).ok_or_else(|| invalid(format!("not an Item ID: {id}")))?;
    item_id::with(bytes, &id).map_err(|e| invalid(e.to_string()))
}

pub fn import_image(
    header: &[u8],
    size: u64,
    width: u32,
    height: u32,
    has_alpha: Option<bool>,
) -> ImageImport {
    penta_drawing::import_image(header, size, (width, height), has_alpha)
}

#[cfg(test)]
mod tests {
    use super::*;
    use penta_drawing::{Editor, Embedded, ExportScope};

    const DRAWING: &[u8] = br#"{"type":"excalidraw","elements":[
        {"id":"a","type":"rectangle","x":10,"y":20,"width":30,"height":40}]}"#;

    #[test]
    fn the_drawing_of_a_scope_goes_into_a_png_and_comes_out() {
        let drawing = Editor::new().drawing_of(ExportScope::Scene).unwrap();
        let mut png = b"\x89PNG\r\n\x1a\n".to_vec();
        // IEND with its CRC.
        png.extend_from_slice(b"\0\0\0\0IEND\xaeB`\x82");

        let image_file = penta_drawing::embed_drawing(&png, &drawing).unwrap();

        assert!(matches!(
            penta_drawing::extract_drawing(&image_file),
            Some(Embedded::Compressed(bytes)) if bytes == drawing
        ));
        assert!(penta_drawing::embed_drawing(b"no png", &drawing).is_none());
    }

    #[test]
    fn a_drawing_is_the_same_drawing_as_itself_and_nothing_that_is_none() {
        assert!(are_same_drawing(DRAWING, DRAWING));
        assert!(!are_same_drawing(DRAWING, b"not a drawing"));
    }

    #[test]
    fn an_item_id_is_stamped_and_read_back() {
        assert_eq!(item_id(DRAWING), None);
        let id = ItemId::new(&mut penta_base::random::Entropy::from_system()).to_string();

        let stamped = with_item_id(DRAWING, &id).unwrap();

        assert_eq!(item_id(&stamped), Some(id));
    }

    #[test]
    fn stamping_fails_with_a_message_for_a_bad_id_or_no_drawing() {
        let LoadError::Invalid { message } = with_item_id(DRAWING, "nope").unwrap_err();
        assert_eq!(message, "not an Item ID: nope");
        assert!(with_item_id(b"[]", "nope").is_err());
        let id = ItemId::new(&mut penta_base::random::Entropy::from_system()).to_string();
        assert!(with_item_id(b"[]", &id).is_err());
    }

    #[test]
    fn a_small_png_is_imported_as_it_is() {
        let png = b"\x89PNG\r\n\x1a\n";
        let plan = import_image(png, 100, 10, 10, Some(true));
        assert_eq!(
            plan,
            ImageImport::AsIs {
                mime_type: "image/png".into()
            }
        );
    }
}
