//! The names of Drawings, see [`penta_drawing::name`], mirroring `crates/bindings/src/drawing_name.rs`.

use penta_drawing::name;
use wasm_bindgen::prelude::*;

/// The file of the Drawing `name`; none for a name no Drawing can have.
#[wasm_bindgen(js_name = drawingFileName)]
pub fn drawing_file_name(name: &str) -> Option<String> {
    name::file_name(name)
}

/// The Drawings whose files in the Drawings folder are `files`, in their order; `""` for a file that is no Drawing's.
#[wasm_bindgen(js_name = drawingNames)]
pub fn drawing_names(files: Vec<String>) -> Vec<String> {
    let names = files.iter().map(|file| name::of_file(file));
    names
        .map(|name| name.unwrap_or_default().to_owned())
        .collect()
}

/// What an Image File of the Drawing `name` is called.
#[wasm_bindgen(js_name = imageFileName)]
pub fn image_file_name(name: &str) -> String {
    name::image_file_name(name)
}

/// Whether a file outside the app is written as an Image File, by its name.
#[wasm_bindgen(js_name = isImageFile)]
pub fn is_image_file(file: &str) -> bool {
    name::is_image_file(file)
}

/// The name for a Drawing made from `file`, a Disk File or Image File.
#[wasm_bindgen(js_name = drawingNameFromFile)]
pub fn drawing_name_from_file(file: &str) -> String {
    name::from_outside_file(file).to_owned()
}

/// The name of a Drawing made without one at this local time.
#[wasm_bindgen(js_name = untitledDrawingName)]
pub fn untitled_drawing_name(
    year: u32,
    month: u32,
    day: u32,
    hour: u32,
    minute: u32,
    second: u32,
) -> String {
    name::untitled(year, month, day, hour, minute, second)
}

/// The name for a copy of the Drawing `name`.
#[wasm_bindgen(js_name = drawingCopyName)]
pub fn drawing_copy_name(name: &str) -> String {
    name::of_copy(name)
}

/// `wanted`, or the first of "<wanted> 2", … that isn't `taken`, whatever the case.
#[wasm_bindgen(js_name = freeDrawingName)]
pub fn free_drawing_name(wanted: &str, taken: Vec<String>) -> String {
    name::free(wanted, taken.iter().map(String::as_str))
}
