//! The Drawing files surface (`interface/drawing_files.bind`), mirroring
//! `crates/bindings/src/drawing_files.rs`. The rules live in `penta-drawing`; this adapts the
//! few functions whose signatures the interface format can't state as they are.

use penta_base::item_id::ItemId;
use penta_drawing::item_id;

/// Why a file could not be read as a Drawing, in words fit for a user.
#[derive(Debug)]
pub enum LoadError {
    Invalid { message: String },
}

impl std::fmt::Display for LoadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let Self::Invalid { message } = self;
        f.write_str(message)
    }
}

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

#[cfg(test)]
mod tests {
    use super::*;

    const DRAWING: &[u8] = br#"{"type":"excalidraw","elements":[
        {"id":"a","type":"rectangle","x":10,"y":20,"width":30,"height":40}]}"#;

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
        let id = ItemId::new(&mut penta_base::random::Entropy::from_system()).to_string();
        assert!(with_item_id(b"[]", &id).is_err());
    }
}
