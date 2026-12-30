//! The surface of the core for the Apple app (ADR-0007, ADR-0049): `uniffi` for what is still bound by it, the
//! rest generated from `interface/`; the logic itself lives in the `penta-*` crates. This root holds
//! what the modules share: errors and the text measurer port.

mod bookmarks;
mod books;
mod cli;
mod cloud;
mod command_menu;
mod drawing;
mod drawing_files;
mod drawing_name;
mod item_id;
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

uniffi::setup_scaffolding!("pentaCore");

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
