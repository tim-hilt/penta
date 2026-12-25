//! The pictures surface of the web app, mirroring the UniFFI one in
//! `crates/bindings`. The rules live in `penta_base::pictures` and, for a
//! Drawing's images, in `penta_drawing::import_image`. A picture's `header` is
//! its first `pictureHeaderLength` bytes.

use penta_base::pictures;
use penta_drawing::ImageImport;
use wasm_bindgen::prelude::*;

record!(
    /// What a picture is encoded as: its MIME type and quality (0 to 1).
    pub struct PictureEncoding {
        #[wasm_bindgen(js_name = mimeType)]
        pub mime_type: String,
        pub quality: f64,
    }
);

record!(
    /// How to make the file of an image to insert: the bytes as they came, of
    /// type `mime_type`, if there are no attempts; else the first of them (a long
    /// side in pixels with a quality each) that gives at most `max_size` bytes.
    pub struct ImageImportPlan {
        #[wasm_bindgen(js_name = mimeType)]
        pub mime_type: String,
        #[wasm_bindgen(js_name = longSides)]
        pub long_sides: Vec<u32>,
        pub qualities: Vec<f64>,
        #[wasm_bindgen(js_name = maxSize)]
        pub max_size: f64,
    }
);

/// How many first bytes of a picture the functions that take a `header` need.
#[wasm_bindgen(js_name = pictureHeaderLength)]
pub fn picture_header_length() -> usize {
    pictures::HEADER
}

/// The MIME type of a picture every browser reads; none for any other.
#[wasm_bindgen(js_name = pictureMimeType)]
pub fn picture_mime_type(header: &[u8]) -> Option<String> {
    pictures::mime_type(header).map(str::to_owned)
}

/// What to encode a picture as before it is kept as an Attachment; none for one
/// that is kept as it is.
#[wasm_bindgen(js_name = attachmentEncoding)]
pub fn attachment_encoding(header: &[u8]) -> Option<PictureEncoding> {
    pictures::attachment_encoding(header).map(|encoding| PictureEncoding {
        mime_type: encoding.mime_type,
        quality: encoding.quality,
    })
}

/// How to import the image of `width` x `height` pixels, as shown, whose file
/// has `size` bytes; see [`penta_drawing::import_image`]. The browser doesn't
/// tell whether a picture has transparency.
#[wasm_bindgen(js_name = importImage)]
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
