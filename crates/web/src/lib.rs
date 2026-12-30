//! Wasm exports of the core for the web app (ADR-0014). Names mirror the
//! Apple surface in `crates/bindings` (in camelCase, as the TS client writes
//! them); a change that surface gets and the web app needs is made here too.
//!
//! One module per concern, as in the bindings. This root holds what the modules
//! share: the text measurer port and the start function.

use std::sync::Arc;

/// Measures text for the core; implemented by clients with their font machinery. See
/// [`penta_drawing::TextMeasurer`].
pub trait TextMeasurer: Send + Sync {
    /// The advance width in Scene units of `text`, a single line, set in `font` at `font_size`.
    fn line_width(&self, text: String, font: penta_drawing::Font, font_size: f64) -> f64;
}

/// Lets the core call a client's measurer.
struct Measurer(Arc<dyn TextMeasurer>);

impl penta_drawing::TextMeasurer for Measurer {
    fn line_width(&self, text: &str, font: penta_drawing::Font, font_size: f64) -> f64 {
        self.0.line_width(text.to_owned(), font, font_size)
    }
}

/// Runs when the module loads: the browser has no system time for the core to ask for, and
/// anything that makes random ids needs it.
fn start() {
    penta_drawing::set_clock(generated::date_now);
}

/// A plain copy of what the core gives, for the client to read: its public
/// fields are read-only in JS. (`wasm-bindgen` would export a setter for each,
/// which nobody calls and every visitor downloads.) All fields must be public.
/// Only the cloud module is left with it (ticket 38).
macro_rules! record {
    ($(#[$meta:meta])* pub struct $name:ident {
        $($(#[$field_meta:meta])* pub $field:ident: $type:ty),* $(,)?
    }) => {
        $(#[$meta])*
        #[wasm_bindgen(getter_with_clone)]
        pub struct $name {
            $($(#[$field_meta])* #[wasm_bindgen(readonly)] pub $field: $type),*
        }
    };
}

/// `strings` as the core takes them.
fn owned(strings: Vec<&str>) -> Vec<String> {
    strings.into_iter().map(str::to_owned).collect()
}

// Declared after the macro: a `macro_rules!` is only in scope below it.
mod bookmarks;
mod cloud;
mod command_menu;
mod drawing;
mod drawing_files;
mod drawing_name;
mod item_id;
mod notes;
mod pictures;
mod search;
mod tasks;

// What `penta-bindgen` writes from `interface/` (ADR-0049): exports without `wasm-bindgen`,
// which the generated `web/generated/penta.js` calls.
mod generated {
    include!(concat!(env!("OUT_DIR"), "/generated.rs"));
}
