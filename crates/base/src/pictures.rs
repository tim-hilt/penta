//! What becomes of a picture the user hands over: one every browser reads is
//! kept byte for byte, any other is converted. The rules are here, once for all
//! clients; decoding and encoding are the clients', with what their system has.
//!
//! Functions here take a picture's first bytes, `HEADER` of them; more do no harm.

use crate::attachments;

/// How many first bytes tell a format.
pub const HEADER: usize = attachments::HEADER;

pub const PNG: &str = "image/png";
pub const JPEG: &str = "image/jpeg";

/// The `ftyp` brands of a HEIC or HEIF picture: a photo of an Apple device.
const HEIC_BRANDS: [&[u8]; 8] = [
    b"heic", b"heix", b"heim", b"heis", b"hevc", b"hevx", b"mif1", b"msf1",
];

/// The MIME type of a picture every browser reads; none for any other.
pub fn mime_type(header: &[u8]) -> Option<&'static str> {
    Some(match attachments::image_extension(header)? {
        "png" => PNG,
        "jpg" => JPEG,
        "gif" => "image/gif",
        "webp" => "image/webp",
        _ => return None,
    })
}

/// Whether it is a HEIC or HEIF, which only Apple's systems read.
pub fn is_heic(header: &[u8]) -> bool {
    header.get(4..8) == Some(b"ftyp")
        && (header.get(8..12)).is_some_and(|brand| HEIC_BRANDS.contains(&brand))
}

/// What a picture is encoded as.
#[derive(Debug, Clone, PartialEq)]
pub struct Encoding {
    /// `PNG` or `JPEG`.
    pub mime_type: String,
    /// 0 to 1; it matters to a JPEG only.
    pub quality: f64,
}

/// What to encode a picture as before it is kept as an Attachment (ADR-0029), at
/// its full size; none for one that is kept as it is. A HEIC becomes a JPEG of
/// high quality (a photo as PNG is many times the size), any other a PNG.
pub fn attachment_encoding(header: &[u8]) -> Option<Encoding> {
    if mime_type(header).is_some() {
        return None;
    }
    let (mime_type, quality) = if is_heic(header) {
        (JPEG, 0.9)
    } else {
        (PNG, 1.0)
    };
    Some(Encoding {
        mime_type: mime_type.to_owned(),
        quality,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEIC: &[u8] = b"\0\0\0\x18ftypheic\0\0\0\0";

    #[test]
    fn the_formats_every_browser_reads_have_a_mime_type() {
        assert_eq!(mime_type(b"\x89PNG\r\n\x1a\n"), Some("image/png"));
        assert_eq!(mime_type(b"\xff\xd8\xff\xe0"), Some("image/jpeg"));
        assert_eq!(mime_type(b"GIF89a"), Some("image/gif"));
        assert_eq!(mime_type(b"RIFF\0\0\0\0WEBPVP8 "), Some("image/webp"));
        for other in [b"BM\x01\x02\x03".as_slice(), b"RIFF\0\0\0\0WAVE", HEIC, b""] {
            assert_eq!(mime_type(other), None);
        }
        // A Video is an Attachment, but no picture.
        assert_eq!(mime_type(b"\0\0\0\x18ftypisom"), None);
    }

    #[test]
    fn only_a_heic_is_one() {
        assert!(is_heic(HEIC) && is_heic(b"\0\0\0\x18ftypmif1"));
        assert!(!is_heic(b"\0\0\0\x18ftypisom") && !is_heic(b"\0\0\0\x18ftyp") && !is_heic(b""));
    }

    #[test]
    fn an_attachment_is_converted_only_if_browsers_cannot_read_it() {
        assert_eq!(attachment_encoding(b"GIF89a"), None);
        let encoding = |header| attachment_encoding(header).map(|e| (e.mime_type, e.quality));
        assert_eq!(encoding(HEIC), Some((JPEG.to_owned(), 0.9)));
        assert_eq!(encoding(b"II*\0 a TIFF"), Some((PNG.to_owned(), 1.0)));
    }
}
