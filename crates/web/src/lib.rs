//! Wasm exports of the core for the web app (ADR-0014). Names mirror the
//! Apple surface in `crates/bindings` (in camelCase, as the TS client writes
//! them); a change that surface gets and the web app needs is made here too.
//!
//! One module per concern, as in the bindings. This root holds what the modules
//! share: the enum-mirroring macro, the text measurer port and the start hook.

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

/// `strings` as the core takes them.
fn owned(strings: Vec<&str>) -> Vec<String> {
    strings.into_iter().map(str::to_owned).collect()
}

// Declared after the macros: a `macro_rules!` is only in scope below it.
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
