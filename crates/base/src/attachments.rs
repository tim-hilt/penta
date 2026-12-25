//! Attachments shared by the Contexts that keep them beside their text
//! (ADR-0029, ADR-0044): Images in PNG, JPEG, GIF and WebP and Videos in MP4 and
//! MOV, named `<id>.<ext>`.

use crate::item_id::ItemId;
use crate::random::Entropy;
use std::io::{self, Read};
use std::path::Path;

/// How many first bytes tell a format.
pub(crate) const HEADER: usize = 12;

/// The extensions of Images.
const IMAGE_EXTENSIONS: [&str; 4] = ["png", "jpg", "gif", "webp"];

/// The extensions of Videos.
const VIDEO_EXTENSIONS: [&str; 2] = ["mp4", "mov"];

/// The `ftyp` brands of an MP4; `qt  ` is a MOV. Others (HEIC's `heic`, 3GP...)
/// are no kept Video.
const MP4_BRANDS: [&[u8]; 10] = [
    b"isom", b"iso2", b"iso4", b"iso5", b"iso6", b"mp41", b"mp42", b"avc1", b"M4V ", b"dash",
];

/// The extension of a kept format by its first bytes: PNG, JPEG, GIF, WebP, MP4
/// or MOV; none for anything else, which a client converts to PNG first (an
/// Image) or refuses (a Video).
pub fn extension(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some("png")
    } else if bytes.starts_with(b"\xff\xd8\xff") {
        Some("jpg")
    } else if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        Some("gif")
    } else if bytes.len() >= 12 && &bytes[..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        Some("webp")
    } else if bytes.len() >= HEADER && &bytes[4..8] == b"ftyp" {
        match &bytes[8..12] {
            b"qt  " => Some("mov"),
            brand => MP4_BRANDS.contains(&brand).then_some("mp4"),
        }
    } else {
        None
    }
}

/// Whether `bytes` are a kept Image or Video.
pub fn is_attachment(bytes: &[u8]) -> bool {
    extension(bytes).is_some()
}

/// Like `extension`, for an Image only: what keeps pictures and no Videos
/// (a Bookmark's Article) takes this.
pub fn image_extension(bytes: &[u8]) -> Option<&'static str> {
    extension(bytes).filter(|e| IMAGE_EXTENSIONS.contains(e))
}

/// Whether `bytes` are a kept Image.
pub fn is_image(bytes: &[u8]) -> bool {
    image_extension(bytes).is_some()
}

/// A new Attachment's file name, `<random id>.<extension>`, also its reference.
pub fn new_reference(extension: &str) -> String {
    format!("{}.{extension}", ItemId::new(&mut Entropy::from_system()))
}

/// The extension of the file at `path` by its first bytes, never reading more.
pub fn file_extension(path: &Path) -> io::Result<Option<&'static str>> {
    let mut header = Vec::with_capacity(HEADER);
    std::fs::File::open(path)?
        .take(HEADER as u64)
        .read_to_end(&mut header)?;
    Ok(extension(&header))
}

/// Whether a reference names a Video, by its extension.
pub fn is_video(reference: &str) -> bool {
    reference
        .rsplit_once('.')
        .is_some_and(|(_, extension)| VIDEO_EXTENSIONS.contains(&extension))
}

/// Whether a file name is an Attachment's: `<id>.<ext>` with a kept format's extension.
pub fn is_attachment_file(name: &str) -> bool {
    is_image_file(name) || is_file_with(name, &VIDEO_EXTENSIONS)
}

/// Whether a file name is an Image's: `<id>.<ext>` with a kept picture extension.
pub fn is_image_file(name: &str) -> bool {
    is_file_with(name, &IMAGE_EXTENSIONS)
}

fn is_file_with(name: &str, extensions: &[&str]) -> bool {
    name.split_once('.').is_some_and(|(id, extension)| {
        ItemId::parse(id).is_some() && extensions.contains(&extension)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_are_told_by_their_first_bytes() {
        assert_eq!(extension(b"\x89PNG\r\n\x1a\n"), Some("png"));
        assert_eq!(extension(b"\xff\xd8\xff\xe0"), Some("jpg"));
        assert_eq!(extension(b"GIF89a"), Some("gif"));
        assert_eq!(extension(b"RIFF\x01\x00\x00\x00WEBPVP8 "), Some("webp"));
        assert_eq!(extension(b"II*\0 rest"), None);
        assert!(is_attachment(b"GIF87a") && !is_attachment(b""));
    }

    #[test]
    fn a_video_is_no_image() {
        assert_eq!(image_extension(b"GIF89a"), Some("gif"));
        assert_eq!(image_extension(&ftyp(b"isom")), None);
        assert!(is_image(b"GIF89a") && !is_image(&ftyp(b"qt  ")));
        assert!(is_image_file("aaaaaaaaaaaa.png") && !is_image_file("aaaaaaaaaaaa.mp4"));
    }

    /// The first bytes of a file with this `ftyp` major brand.
    fn ftyp(brand: &[u8]) -> Vec<u8> {
        [b"\0\0\0\x18ftyp", brand, b"\0\0\0\0"].concat()
    }

    #[test]
    fn mp4_and_mov_are_told_by_their_ftyp_brand() {
        assert_eq!(extension(&ftyp(b"isom")), Some("mp4"));
        assert_eq!(extension(&ftyp(b"mp42")), Some("mp4"));
        assert_eq!(extension(&ftyp(b"qt  ")), Some("mov"));
        // Neither a HEIC photo nor MKV, AVI, WebM or text is a kept Video.
        assert_eq!(extension(&ftyp(b"heic")), None);
        assert_eq!(extension(b"\x1a\x45\xdf\xa3\x93\x42\x82\x88matroska"), None);
        assert_eq!(extension(b"RIFF\x01\x00\x00\x00AVI LIST"), None);
        assert_eq!(extension(b"\0\0\0\x18ftyp"), None);
    }

    #[test]
    fn a_files_format_is_told_by_its_first_bytes_only() {
        let fixture = |name: &str| {
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("tests/fixtures")
                .join(name)
        };
        assert_eq!(file_extension(&fixture("small.mp4")).unwrap(), Some("mp4"));
        assert_eq!(file_extension(&fixture("small.mov")).unwrap(), Some("mov"));
        assert_eq!(file_extension(&fixture("not-a-video.txt")).unwrap(), None);
        assert!(file_extension(&fixture("missing.mp4")).is_err());
    }

    #[test]
    fn only_an_id_with_a_kept_extension_names_an_attachment() {
        for name in ["aaaaaaaaaaaa.png", "aaaaaaaaaaaa.mp4", "aaaaaaaaaaaa.mov"] {
            assert!(is_attachment_file(name), "{name}");
        }
        assert!(is_video("aaaaaaaaaaaa.mov") && is_video("Tasks/a.mp4") && !is_video("a.png"));
        for name in [
            "aaaaaaaaaaaa.mkv",
            "aaaaaaaaaaaa.avi",
            "bad.mp4",
            "aaaaaaaaaaaa.MP4",
            "aaaaaaaaaaaa.md",
            "../a.png",
            "x.png",
            "AAAAAAAAAAAA.png",
        ] {
            assert!(!is_attachment_file(name), "{name}");
        }
    }
}
