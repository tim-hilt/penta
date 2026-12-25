//! The pictures surface of the UniFFI library (ADR-0007). The rules live in
//! `penta_base::pictures`.

use penta_base::pictures::{self, Encoding as PictureEncoding};

/// What a picture is encoded as.
#[uniffi::remote(Record)]
pub struct PictureEncoding {
    /// `image/png` or `image/jpeg`.
    pub mime_type: String,
    /// 0 to 1; it matters to a JPEG only.
    pub quality: f64,
}

/// How many first bytes of a picture the functions that take a `header` need.
#[uniffi::export]
pub fn picture_header_length() -> u32 {
    pictures::HEADER as u32
}

/// What to encode the picture starting with `header` as before it is kept as an
/// Attachment; none for one that is kept as it is.
#[uniffi::export]
pub fn attachment_encoding(header: Vec<u8>) -> Option<PictureEncoding> {
    pictures::attachment_encoding(&header)
}
