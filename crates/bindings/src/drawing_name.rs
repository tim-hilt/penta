//! The names of Drawings, see [`penta_drawing::name`].

use penta_drawing::name;

/// The file of the Drawing `name`; none for a name no Drawing can have.
#[uniffi::export]
pub fn drawing_file_name(name: String) -> Option<String> {
    name::file_name(&name)
}

/// The Drawings whose files in the Drawings folder are `files`, in their order; `nil` for a file that is no Drawing's.
#[uniffi::export]
pub fn drawing_names(files: Vec<String>) -> Vec<Option<String>> {
    let names = files.iter().map(|file| name::of_file(file));
    names.map(|name| name.map(str::to_owned)).collect()
}

/// What an Image File of the Drawing `name` is called.
#[uniffi::export]
pub fn image_file_name(name: String) -> String {
    name::image_file_name(&name)
}

/// Whether a file outside the app is written as an Image File, by its name.
#[uniffi::export]
pub fn is_image_file(file: String) -> bool {
    name::is_image_file(&file)
}

/// The name for a Drawing made from `file`, a Disk File or Image File.
#[uniffi::export]
pub fn drawing_name_from_file(file: String) -> String {
    name::from_outside_file(&file).to_owned()
}

/// The name of a Drawing made without one at this local time.
#[uniffi::export]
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
#[uniffi::export]
pub fn drawing_copy_name(name: String) -> String {
    name::of_copy(&name)
}

/// `wanted`, or the first of "<wanted> 2", … that isn't `taken`, whatever the case.
#[uniffi::export]
pub fn free_drawing_name(wanted: String, taken: Vec<String>) -> String {
    name::free(&wanted, taken.iter().map(String::as_str))
}
