//! The Image File container (ADR-0041): a PNG with the Drawing embedded the
//! way excalidraw.com's "Embed scene" does it (`data/image.ts`,
//! `data/encode.ts` at the pinned commit).
//!
//! The Drawing sits in one `tEXt` chunk named `application/vnd.excalidraw+json`,
//! the first `tEXt` of the file. Its Latin-1 text is
//! `{"version":"1","encoding":"bstring","compressed":true,"encoded":"…"}`,
//! where `encoded` is the zlib bytes as a byte string (one character per
//! byte). This module has no zlib: clients deflate before [`embed`] and
//! inflate what [`extract`] reports as [`Embedded::Compressed`].

use penta_base::json::{Value, parse};

const SIGNATURE: &[u8; 8] = b"\x89PNG\r\n\x1a\n";
/// The keyword of the chunk, which is also Excalidraw's MIME type.
const KEYWORD: &[u8] = b"application/vnd.excalidraw+json";

/// The Drawing found in an Image File.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Embedded {
    /// zlib-deflated `.excalidraw` document.
    Compressed(Vec<u8>),
    /// The `.excalidraw` document itself.
    Plain(Vec<u8>),
}

/// `png` with `deflated` (a zlib-deflated `.excalidraw` document) embedded,
/// replacing any Drawing that is embedded already. The picture's chunks are
/// kept byte for byte. `None` if `png` is not a PNG.
pub fn embed(png: &[u8], deflated: &[u8]) -> Option<Vec<u8>> {
    let chunks = Chunks::of(png)?;
    let mut out = Vec::with_capacity(png.len() + deflated.len() + 160);
    out.extend_from_slice(SIGNATURE);
    let mut written = false;
    for chunk in chunks.all.iter().filter(|c| c.embedded().is_none()) {
        // Before `IEND` as excalidraw.com does, yet before any other `tEXt`,
        // as excalidraw.com reads only the first.
        if !written && (chunk.kind == *b"tEXt" || chunk.kind == *b"IEND") {
            write_chunk(&mut out, *b"tEXt", &text_chunk(deflated));
            written = true;
        }
        out.extend_from_slice(chunk.whole);
    }
    Some(out)
}

/// The Drawing embedded in `png`; `None` if it is no PNG, has no such chunk,
/// or the chunk holds no readable Drawing.
pub fn extract(png: &[u8]) -> Option<Embedded> {
    let chunks = Chunks::of(png)?;
    let text = chunks.all.iter().find_map(Chunk::embedded)?;
    let Ok(Value::Object(envelope)) = parse(&latin1_to_string(text)) else {
        // The older form: the chunk holds the document as it is.
        return plain_document(text);
    };
    if envelope.get("type").is_some() {
        return plain_document(text);
    }
    let encoded = envelope.get("encoded")?.as_str()?;
    let bytes = encoded
        .chars()
        .map(|c| u8::try_from(c).ok())
        .collect::<Option<Vec<u8>>>()?;
    match envelope.get("compressed")?.as_bool()? {
        true => Some(Embedded::Compressed(bytes)),
        false => plain_document(&bytes),
    }
}

/// `bytes` if they are a JSON object, else nothing.
fn plain_document(bytes: &[u8]) -> Option<Embedded> {
    let text = String::from_utf8(bytes.to_vec()).unwrap_or_else(|_| latin1_to_string(bytes));
    matches!(parse(&text), Ok(Value::Object(_))).then(|| Embedded::Plain(text.into_bytes()))
}

fn latin1_to_string(bytes: &[u8]) -> String {
    bytes.iter().map(|&b| char::from(b)).collect()
}

/// The data of the `tEXt` chunk: the keyword, a NUL and the envelope as
/// Latin-1, escaped the way `JSON.stringify` escapes a byte string.
fn text_chunk(deflated: &[u8]) -> Vec<u8> {
    let mut data = KEYWORD.to_vec();
    data.push(0);
    data.extend_from_slice(br#"{"version":"1","encoding":"bstring","compressed":true,"encoded":""#);
    for &byte in deflated {
        match byte {
            b'"' => data.extend_from_slice(b"\\\""),
            b'\\' => data.extend_from_slice(b"\\\\"),
            0x08 => data.extend_from_slice(b"\\b"),
            0x0c => data.extend_from_slice(b"\\f"),
            b'\n' => data.extend_from_slice(b"\\n"),
            b'\r' => data.extend_from_slice(b"\\r"),
            b'\t' => data.extend_from_slice(b"\\t"),
            0..0x20 => data.extend_from_slice(format!("\\u{byte:04x}").as_bytes()),
            _ => data.push(byte),
        }
    }
    data.extend_from_slice(b"\"}");
    data
}

struct Chunk<'a> {
    kind: [u8; 4],
    data: &'a [u8],
    /// Length, type, data and CRC as in the file.
    whole: &'a [u8],
}

impl<'a> Chunk<'a> {
    /// The text after the keyword, if this is the Drawing's `tEXt` chunk.
    fn embedded(&self) -> Option<&'a [u8]> {
        if self.kind != *b"tEXt" {
            return None;
        }
        let (keyword, text) = self.data.split_at(self.data.iter().position(|&b| b == 0)?);
        (keyword == KEYWORD).then(|| &text[1..])
    }
}

/// The chunks of a PNG up to and including `IEND`.
struct Chunks<'a> {
    all: Vec<Chunk<'a>>,
}

impl<'a> Chunks<'a> {
    fn of(png: &'a [u8]) -> Option<Self> {
        let mut rest = png.strip_prefix(SIGNATURE)?;
        let mut all = Vec::new();
        loop {
            let length =
                usize::try_from(u32::from_be_bytes(rest.get(..4)?.try_into().ok()?)).ok()?;
            let whole = rest.get(..length.checked_add(12)?)?;
            let kind: [u8; 4] = whole[4..8].try_into().ok()?;
            all.push(Chunk {
                kind,
                data: &whole[8..8 + length],
                whole,
            });
            rest = &rest[whole.len()..];
            if kind == *b"IEND" {
                return Some(Chunks { all });
            }
        }
    }
}

fn write_chunk(out: &mut Vec<u8>, kind: [u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    let start = out.len();
    out.extend_from_slice(&kind);
    out.extend_from_slice(data);
    let crc = crc32(&out[start..]);
    out.extend_from_slice(&crc.to_be_bytes());
}

/// The CRC-32 of PNG chunks.
fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = u32::MAX;
    for &byte in bytes {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            crc = (crc >> 1) ^ (0xEDB8_8320 & (crc & 1).wrapping_neg());
        }
    }
    !crc
}

#[cfg(test)]
mod tests {
    //! Putting a Drawing into a PNG and getting it out again, and reading
    //! what excalidraw.com writes with "Embed scene"
    //! (`fixtures/excalidraw-embedded.png`, made by `generate-image-fixture.mjs`
    //! after excalidraw's `encode`: `drawing.min.excalidraw` deflated).

    use super::*;

    const FROM_EXCALIDRAW: &[u8] = include_bytes!("../tests/fixtures/excalidraw-embedded.png");
    const DOCUMENT: &str = include_str!("../tests/fixtures/drawing.min.excalidraw");

    /// A 1×1 white PNG with an `IDAT` and a `tEXt` of its own.
    fn picture() -> Vec<u8> {
        let mut png = SIGNATURE.to_vec();
        write_chunk(&mut png, *b"IHDR", &[0, 0, 0, 1, 0, 0, 0, 1, 8, 0, 0, 0, 0]);
        write_chunk(&mut png, *b"tEXt", b"Comment\0hello");
        write_chunk(
            &mut png,
            *b"IDAT",
            &[8, 0xd7, 99, 0xf8, 0xff, 0xff, 0x3f, 0, 5, 0xfe, 2, 0xfe],
        );
        write_chunk(&mut png, *b"IEND", &[]);
        png
    }

    /// Every byte value, so that escapes and Latin-1 are all in play.
    fn every_byte() -> Vec<u8> {
        (0..=255).collect()
    }

    fn kinds(png: &[u8]) -> Vec<[u8; 4]> {
        Chunks::of(png)
            .unwrap()
            .all
            .iter()
            .map(|c| c.kind)
            .collect()
    }

    fn assert_valid(png: &[u8]) {
        for chunk in Chunks::of(png).unwrap().all {
            let crc = u32::from_be_bytes(chunk.whole[chunk.whole.len() - 4..].try_into().unwrap());
            assert_eq!(crc, crc32(&chunk.whole[4..chunk.whole.len() - 4]));
        }
    }

    #[test]
    fn crc_is_pngs() {
        assert_eq!(crc32(b"IEND"), 0xAE42_6082);
    }

    #[test]
    fn a_drawing_put_in_comes_out() {
        let png = embed(&picture(), &every_byte()).unwrap();
        assert_eq!(extract(&png), Some(Embedded::Compressed(every_byte())));
    }

    #[test]
    fn the_picture_is_kept_and_the_chunk_is_the_first_text() {
        let before = picture();
        let png = embed(&before, b"x").unwrap();
        assert_valid(&png);
        assert_eq!(
            kinds(&png),
            [*b"IHDR", *b"tEXt", *b"tEXt", *b"IDAT", *b"IEND"]
        );
        assert!(Chunks::of(&png).unwrap().all[1].embedded().is_some());
        let kept = |png: &[u8]| {
            Chunks::of(png)
                .unwrap()
                .all
                .iter()
                .filter(|c| c.embedded().is_none())
                .map(|c| c.whole.to_vec())
                .collect::<Vec<_>>()
        };
        assert_eq!(kept(&png), kept(&before));
    }

    #[test]
    fn the_chunk_is_excalidraws_envelope_in_latin_1() {
        let png = embed(&picture(), b"\xe9\"\n").unwrap();
        let chunks = Chunks::of(&png).unwrap();
        let text = chunks.all[1].embedded().unwrap();
        assert_eq!(
            text,
            b"{\"version\":\"1\",\"encoding\":\"bstring\",\"compressed\":true,\"encoded\":\"\xe9\\\"\\n\"}"
        );
    }

    #[test]
    fn putting_a_drawing_in_replaces_the_one_there() {
        let once = embed(&picture(), b"first").unwrap();
        let twice = embed(&once, b"second").unwrap();
        assert_valid(&twice);
        let embedded = Chunks::of(&twice)
            .unwrap()
            .all
            .iter()
            .filter(|c| c.embedded().is_some())
            .count();
        assert_eq!(embedded, 1);
        assert_eq!(
            extract(&twice),
            Some(Embedded::Compressed(b"second".to_vec()))
        );
    }

    #[test]
    fn no_png_is_no_container() {
        assert_eq!(embed(b"{}", b"x"), None);
        let png = picture();
        assert_eq!(embed(&png[..png.len() - 3], b"x"), None);
        assert_eq!(extract(b"{\"type\":\"excalidraw\"}"), None);
    }

    #[test]
    fn a_png_without_the_chunk_has_no_drawing() {
        assert_eq!(extract(&picture()), None);
    }

    fn with_text(text: &[u8]) -> Vec<u8> {
        let mut data = KEYWORD.to_vec();
        data.push(0);
        data.extend_from_slice(text);
        let mut png = SIGNATURE.to_vec();
        write_chunk(&mut png, *b"IHDR", &[0, 0, 0, 1, 0, 0, 0, 1, 8, 0, 0, 0, 0]);
        write_chunk(&mut png, *b"tEXt", &data);
        write_chunk(&mut png, *b"IEND", &[]);
        png
    }

    #[test]
    fn an_uncompressed_envelope_is_a_plain_document() {
        let png = with_text(
            br#"{"version":"1","encoding":"bstring","compressed":false,"encoded":"{\"type\":\"excalidraw\"}"}"#,
        );
        assert_eq!(
            extract(&png),
            Some(Embedded::Plain(br#"{"type":"excalidraw"}"#.to_vec()))
        );
    }

    #[test]
    fn the_legacy_unencoded_chunk_is_a_plain_document() {
        let png = with_text(br#"{"type":"excalidraw","elements":[]}"#);
        assert_eq!(
            extract(&png),
            Some(Embedded::Plain(
                br#"{"type":"excalidraw","elements":[]}"#.to_vec()
            ))
        );
    }

    #[test]
    fn broken_json_has_no_drawing() {
        assert_eq!(extract(&with_text(b"{\"version\":")), None);
        assert_eq!(extract(&with_text(br#"{"compressed":true}"#)), None);
        assert_eq!(extract(&with_text(b"[1]")), None);
    }

    #[test]
    fn what_excalidraw_embedded_is_read() {
        assert_valid(FROM_EXCALIDRAW);
        let Some(Embedded::Compressed(bytes)) = extract(FROM_EXCALIDRAW) else {
            panic!("no compressed Drawing");
        };
        // Without zlib here: a zlib stream ends in the Adler-32 of what it
        // inflates to, which is the document, and that is a Drawing.
        assert_eq!(bytes[0] & 0x0f, 8);
        let adler = u32::from_be_bytes(bytes[bytes.len() - 4..].try_into().unwrap());
        assert_eq!(adler, adler32(DOCUMENT.as_bytes()));
        assert!(crate::is_drawing(DOCUMENT.as_bytes()));
    }

    fn adler32(bytes: &[u8]) -> u32 {
        let (mut a, mut b) = (1u32, 0u32);
        for &byte in bytes {
            a = (a + u32::from(byte)) % 65521;
            b = (b + a) % 65521;
        }
        b << 16 | a
    }
}
