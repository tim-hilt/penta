//! What a pasted or dropped image becomes before it is inserted (ADR-0003): the
//! core only stores its bytes, so they have to be within the limits Excalidraw
//! has for imports and in a format excalidraw.com reads. Which sizes and
//! qualities to try is decided here; the client decodes and encodes.

use penta_base::pictures::{self, JPEG, PNG};

/// Longest side of an imported image in pixels; larger pictures are downscaled.
pub const MAX_SIDE: u32 = 1440;
/// Largest file of an imported image in bytes.
pub const MAX_SIZE: u64 = 4 * 1024 * 1024;
/// Shrinking stops here: a picture this small has been lost anyway.
const MIN_SIDE: u32 = 32;
/// Qualities of a JPEG to try, best first, at each size.
const JPEG_QUALITIES: [f64; 3] = [0.85, 0.6, 0.4];

/// How the client makes the file of an image, see [`import`].
#[derive(Debug, Clone, PartialEq)]
pub enum ImageImport {
    /// The bytes as they came, of this type.
    AsIs { mime_type: String },
    /// Encoded as `mime_type`: the first of `attempts` that gives at most
    /// `max_size` bytes. If none does, the image can't be imported.
    Encoded {
        mime_type: String,
        attempts: Vec<ImageAttempt>,
        max_size: u64,
    },
}

/// One size and quality to encode an image in.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ImageAttempt {
    /// In pixels, never more than the image has.
    pub long_side: u32,
    /// 0 to 1; it matters to a JPEG only.
    pub quality: f64,
}

/// How to import the image of `width` x `height` pixels (as shown, turned
/// upright) whose file has `size` bytes and starts with `header`
/// ([`pictures::HEADER`] bytes).
///
/// One within the limits in a format browsers read stays exactly as it is. Any
/// other is encoded again: as JPEG if it is one or a photo without transparency
/// (`has_alpha`, `None` where the client can't tell), else as PNG. While that is
/// too large, JPEGs are compressed harder and then all shrink by a quarter.
pub fn import(
    header: &[u8],
    size: u64,
    (width, height): (u32, u32),
    has_alpha: Option<bool>,
) -> ImageImport {
    let mime_type = pictures::mime_type(header);
    let long_side = width.max(height);
    if let Some(mime_type) = mime_type
        && long_side <= MAX_SIDE
        && size <= MAX_SIZE
    {
        return ImageImport::AsIs {
            mime_type: mime_type.to_owned(),
        };
    }

    let as_jpeg = match mime_type {
        Some(JPEG) => true,
        Some(PNG) => false,
        _ => !has_alpha.unwrap_or(!pictures::is_heic(header)),
    };
    let (mime_type, qualities) = if as_jpeg {
        (JPEG, &JPEG_QUALITIES[..])
    } else {
        (PNG, &[1.0][..])
    };
    let sides = std::iter::successors(Some(long_side.min(MAX_SIDE)), |side| {
        Some(side * 3 / 4).filter(|&side| side >= MIN_SIDE)
    });
    let attempts = sides.flat_map(|long_side| {
        qualities
            .iter()
            .map(move |&quality| ImageAttempt { long_side, quality })
    });
    ImageImport::Encoded {
        mime_type: mime_type.to_owned(),
        attempts: attempts.collect(),
        max_size: MAX_SIZE,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PNG_FILE: &[u8] = b"\x89PNG\r\n\x1a\n";
    const JPEG_FILE: &[u8] = b"\xff\xd8\xff\xe0";
    const WEBP_FILE: &[u8] = b"RIFF\0\0\0\0WEBP";
    const TIFF_FILE: &[u8] = b"II*\0";
    const HEIC_FILE: &[u8] = b"\0\0\0\x18ftypheic";

    /// The type, and the sizes with their qualities, an image is encoded in.
    fn encoded(import: ImageImport) -> (String, Vec<(u32, f64)>) {
        let ImageImport::Encoded {
            mime_type,
            attempts,
            max_size,
        } = import
        else {
            panic!("kept as it is");
        };
        assert_eq!(max_size, 4 << 20);
        let attempts = attempts.iter().map(|a| (a.long_side, a.quality));
        (mime_type, attempts.collect())
    }

    #[test]
    fn an_image_within_the_limits_stays_as_it_is() {
        for (header, mime_type) in [(PNG_FILE, "image/png"), (WEBP_FILE, "image/webp")] {
            assert_eq!(
                import(header, MAX_SIZE, (1440, 20), Some(true)),
                ImageImport::AsIs {
                    mime_type: mime_type.into()
                }
            );
        }
    }

    #[test]
    fn a_png_too_large_shrinks_by_a_quarter_at_a_time() {
        let (mime_type, attempts) = encoded(import(PNG_FILE, 10, (1000, 3000), Some(false)));
        assert_eq!(mime_type, "image/png");
        assert_eq!(attempts[..3], [(1440, 1.0), (1080, 1.0), (810, 1.0)]);
        assert!(attempts.last().unwrap().0 >= MIN_SIDE);
    }

    #[test]
    fn a_jpeg_too_large_is_compressed_harder_before_it_shrinks() {
        let (mime_type, attempts) = encoded(import(JPEG_FILE, MAX_SIZE + 1, (1400, 1400), None));
        assert_eq!(mime_type, "image/jpeg");
        assert_eq!(
            attempts[..4],
            [(1400, 0.85), (1400, 0.6), (1400, 0.4), (1050, 0.85)]
        );
    }

    #[test]
    fn other_formats_become_a_jpeg_only_without_transparency() {
        let mime_type = |header, has_alpha| encoded(import(header, 10, (40, 40), has_alpha)).0;
        assert_eq!(mime_type(TIFF_FILE, Some(true)), "image/png");
        assert_eq!(mime_type(TIFF_FILE, Some(false)), "image/jpeg");
        // Unknown: only a HEIC is surely a photo.
        assert_eq!(mime_type(TIFF_FILE, None), "image/png");
        assert_eq!(mime_type(HEIC_FILE, None), "image/jpeg");
    }

    #[test]
    fn even_a_tiny_image_is_tried_once() {
        let (_, attempts) = encoded(import(TIFF_FILE, 10, (16, 16), Some(true)));
        assert_eq!(attempts, [(16, 1.0)]);
    }
}
