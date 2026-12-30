//! Wasm exports of the core for the web app (ADR-0014). Names mirror the
//! Apple surface in `crates/bindings` (in camelCase, as the TS client writes
//! them); a change that surface gets and the web app needs is made here too.
//!
//! One module per concern, as in the bindings. This root holds what the modules
//! share: the enum-mirroring macro, the text measurer port, Item IDs and the
//! start hook.

use penta_base::item_id::ItemId;
use penta_base::random::Entropy;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    /// A JS object that measures text for the core: the client's font
    /// machinery. See [`penta_drawing::TextMeasurer`].
    pub type TextMeasurer;

    /// The advance width in Scene units of `text`, a single line, set in
    /// `font` at `font_size`.
    #[wasm_bindgen(method, js_name = lineWidth)]
    fn line_width(this: &TextMeasurer, text: &str, font: drawing::Font, font_size: f64) -> f64;

    /// `Date.now()`: milliseconds since 1970.
    #[wasm_bindgen(js_namespace = Date, js_name = now)]
    fn date_now() -> f64;
}

/// Runs when the module loads: the browser has no system time for the core to
/// ask for, and anything that makes random ids needs it.
#[wasm_bindgen(start)]
fn start() {
    penta_drawing::set_clock(date_now);
}

/// Lets the core call a client's measurer.
struct Measurer(TextMeasurer);

// SAFETY: wasm is single-threaded, so the JS object is never touched from
// another thread.
unsafe impl Send for Measurer {}
unsafe impl Sync for Measurer {}

impl penta_drawing::TextMeasurer for Measurer {
    fn line_width(&self, text: &str, font: penta_drawing::Font, font_size: f64) -> f64 {
        self.0.line_width(text, font.into(), font_size)
    }
}

/// Mirrors of the core's input and Tool enums: `wasm-bindgen` exports its own
/// C-like enums, so each core enum has one here with the same variants.
macro_rules! mirror_enum {
    ($(#[$meta:meta])* $name:ident { $($variant:ident),* $(,)? }) => {
        mirror_enum!($(#[$meta])* $name in penta_drawing::$name { $($variant),* });
    };
    ($(#[$meta:meta])* $name:ident in $core:path { $($variant:ident),* $(,)? }) => {
        $(#[$meta])*
        #[wasm_bindgen]
        #[derive(Clone, Copy)]
        pub enum $name { $($variant),* }

        impl From<$name> for $core {
            fn from(value: $name) -> Self {
                match value { $($name::$variant => Self::$variant),* }
            }
        }

        impl From<$core> for $name {
            fn from(value: $core) -> Self {
                match value { $(<$core>::$variant => Self::$variant),* }
            }
        }
    };
}

/// A plain copy of what the core gives, for the client to read: its public
/// fields are read-only in JS. (`wasm-bindgen` would export a setter for each,
/// which nobody calls and every visitor downloads.) All fields must be public.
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

/// A new Item ID.
#[wasm_bindgen(js_name = newItemId)]
pub fn new_item_id() -> String {
    ItemId::new(&mut Entropy::from_system()).to_string()
}

/// The new Item IDs that Items need, given the ones they hold now, oldest
/// first (`""`: holds none): each entry is `""` where the Item keeps its own,
/// and the new Item ID where it has none or the same as an older Item.
#[wasm_bindgen(js_name = claimItemIds)]
pub fn claim_item_ids(oldest_first: Vec<String>) -> Vec<String> {
    penta_base::item_id::claim(&oldest_first)
        .into_iter()
        .map(|id| id.map(|id| id.to_string()).unwrap_or_default())
        .collect()
}

/// Whether a file name is an Attachment's or an image's, `<id>.<ext>`, so that
/// it names no other file.
#[wasm_bindgen(js_name = isAttachmentFile)]
pub fn is_attachment_file(name: &str) -> bool {
    penta_base::attachments::is_attachment_file(name)
}

// Declared after the macros: a `macro_rules!` is only in scope below it.
mod bookmarks;
mod bridge;
mod cloud;
mod command_menu;
mod drawing;
mod drawing_name;
mod markdown;
mod notes;
mod pictures;
mod search;
mod tasks;

// What `penta-bindgen` writes from `interface/` (ADR-0049): exports without `wasm-bindgen`,
// which the generated `web/generated/penta.js` calls.
mod generated {
    include!(concat!(env!("OUT_DIR"), "/generated.rs"));
}
