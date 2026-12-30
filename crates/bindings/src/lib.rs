//! UniFFI surface of the core (ADR-0007). Foreign clients see exactly what is
//! exported here, one module per concern; the logic itself lives in the
//! `penta-*` crates. This root holds what the modules share: errors, the text
//! measurer port and Item IDs.

mod bookmarks;
mod books;
mod bridge;
mod cli;
mod cloud;
mod command_menu;
mod drawing;
mod drawing_name;
mod markdown;
mod notes;
mod pictures;
mod tasks;
mod transport;

/// What `penta-bindgen` generates from `interface/` (ADR-0049), with its runtime;
/// its `extern "C"` functions are linked by name.
mod generated {
    include!(concat!(env!("OUT_DIR"), "/generated.rs"));
}

use std::fmt;
use std::sync::Arc;

use penta_base::item_id::ItemId;
use penta_base::random::Entropy;

uniffi::setup_scaffolding!("pentaCore");

/// A new Item ID.
#[uniffi::export]
pub fn new_item_id() -> String {
    ItemId::new(&mut Entropy::from_system()).to_string()
}

/// The new Item IDs that Items need, given the ones they hold now, oldest
/// first (`nil`: holds none): each entry is `nil` where the Item keeps its
/// own, and the new Item ID where it has none or the same as an older Item.
#[uniffi::export]
pub fn claim_item_ids(oldest_first: Vec<Option<String>>) -> Vec<Option<String>> {
    let held: Vec<&str> = oldest_first
        .iter()
        .map(|id| id.as_deref().unwrap_or(""))
        .collect();
    penta_base::item_id::claim(&held)
        .into_iter()
        .map(|id| id.map(|id| id.to_string()))
        .collect()
}

/// Why a file could not be opened as a Drawing, in words fit for a user.
#[derive(Debug, uniffi::Error)]
pub enum LoadError {
    Invalid { message: String },
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let LoadError::Invalid { message } = self;
        f.write_str(message)
    }
}

impl From<penta_drawing::LoadError> for LoadError {
    fn from(error: penta_drawing::LoadError) -> Self {
        LoadError::Invalid {
            message: error.to_string(),
        }
    }
}

/// Measures text for the core; implemented by clients with their font
/// machinery. See [`penta_drawing::TextMeasurer`].
#[uniffi::export(with_foreign)]
pub trait TextMeasurer: Send + Sync {
    /// The advance width in Scene units of `text`, a single line, set in
    /// `font` at `font_size`.
    fn line_width(&self, text: String, font: penta_drawing::Font, font_size: f64) -> f64;
}

/// Lets the core call a client's measurer.
pub(crate) struct Measurer(Arc<dyn TextMeasurer>);

impl penta_drawing::TextMeasurer for Measurer {
    fn line_width(&self, text: &str, font: penta_drawing::Font, font_size: f64) -> f64 {
        self.0.line_width(text.to_owned(), font, font_size)
    }
}

#[cfg(test)]
mod tests {
    use super::generated::runtime::{Decode, Reader};
    use super::generated::*;
    use penta_base::accent;

    #[test]
    fn generated_functions_pass_numbers_booleans_and_records_through() {
        assert_eq!(penta_default_accent(), accent::DEFAULT);
        for dark in [false, true] {
            let shades = accent::shades(0xFFCC00, dark);
            let bytes = penta_accent_shades(0xFFCC00, dark).into_bytes();
            let mut reader = Reader::new(&bytes);
            assert_eq!(accent::Shades::decode(&mut reader), Ok(shades));
            assert_eq!(reader.remaining(), 0);
        }
    }
}
