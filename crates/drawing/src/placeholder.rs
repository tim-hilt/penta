//! What is drawn in an image's box while the client has no pixels for its
//! file: Excalidraw's placeholder (`drawImagePlaceholder`), a grey box with a
//! picture icon, or a crossed-out one if loading the file failed.
//!
//! The parts are described like any other fill, in the image's own frame (see
//! [`Image::placeholder_start`]), so clients stay free of SVG: they only fill
//! paths. Whether the file failed is not only the `status` of the image (the
//! client may find the bytes undecodable), so both icons are described.

use crate::geometry::{Geometry, Verb};

use Verb::{Cubic as C, Line as L, Move as M};

/// Excalidraw's light and dark placeholder backgrounds.
const fn background(dark: bool) -> u32 {
    if dark { 0x2e2e_2eff } else { 0xe7e7_e7ff }
}
/// The icon is a picture of its own in both themes.
const ICON_COLOR: u32 = 0x8888_88ff;
/// The icon is at most this large, in Scene units.
const LARGEST_ICON: f32 = 100.0;
/// The icon is at most this part of the box's shorter side.
const ICON_SHARE: f32 = 0.4;

/// A path as the geometry has it: verbs with their operands back to back.
struct Artwork {
    verbs: &'static [Verb],
    coords: &'static [f32],
}

/// One path of an icon, placed as the SVG source places it: scaled, then
/// moved, in the icon's own box.
struct Piece {
    artwork: &'static Artwork,
    scale: f32,
    translation: (f32, f32),
}

/// An icon: its pieces and the side of the square they are drawn in.
struct Icon {
    pieces: &'static [Piece],
    size: f32,
}

// Excalidraw's own icons (Font Awesome "image", and the same with a "ban"
// sign); the numbers are from its SVG sources, with the paths turned into
// absolute moves, lines and cubics.

const PICTURE_ICON: Icon = Icon {
    pieces: &[Piece {
        artwork: &PICTURE,
        scale: 1.0,
        translation: (0.0, 0.0),
    }],
    size: 512.0,
};

const CROSSED_OUT_ICON: Icon = Icon {
    pieces: &[
        Piece {
            artwork: &PICTURE,
            scale: 0.81709,
            translation: (124.825, 145.825),
        },
        Piece {
            artwork: &BAN,
            scale: 0.30366,
            translation: (506.822, 60.065),
        },
    ],
    size: 668.0,
};

/// Adds the placeholder of the image added last, a `width` x `height` box, to
/// `geometry`: the box, then (if there is room) the picture icon, then the
/// crossed-out icon.
pub(crate) fn draw(geometry: &mut Geometry, width: f32, height: f32, dark: bool) {
    let mut writer = geometry.placeholder_fill(background(dark));
    writer.move_to(0.0, 0.0);
    writer.line_to(width, 0.0);
    writer.line_to(width, height);
    writer.line_to(0.0, height);

    let size = (width.min(height) * ICON_SHARE).min(LARGEST_ICON);
    if size.is_nan() || size <= 0.0 {
        return;
    }
    let origin = ((width - size) / 2.0, (height - size) / 2.0);
    for icon in [&PICTURE_ICON, &CROSSED_OUT_ICON] {
        let scale = size / icon.size;
        for piece in icon.pieces {
            let at = |x: f32, y: f32| {
                let s = scale * piece.scale;
                (
                    x * s + origin.0 + scale * piece.translation.0,
                    y * s + origin.1 + scale * piece.translation.1,
                )
            };
            let mut writer = geometry.placeholder_fill(ICON_COLOR);
            let mut coords = piece
                .artwork
                .coords
                .as_chunks::<2>()
                .0
                .iter()
                .map(|&[x, y]| at(x, y));
            let mut next = || coords.next().expect("a point per operand pair");
            for verb in piece.artwork.verbs {
                match verb {
                    M => {
                        let (x, y) = next();
                        writer.move_to(x, y);
                    }
                    L => {
                        let (x, y) = next();
                        writer.line_to(x, y);
                    }
                    C => {
                        let ((x1, y1), (x2, y2), (x, y)) = (next(), next(), next());
                        writer.cubic_to(x1, y1, x2, y2, x, y);
                    }
                }
            }
        }
    }
}

const PICTURE: Artwork = Artwork {
    verbs: &[
        M, L, C, L, C, L, C, L, C, M, C, C, C, C, M, L, L, L, C, L, L, C, L, L,
    ],
    coords: &[
        464.0, 448.0, 48.0, 448.0, 21.49, 448.0, 0.0, 426.51, 0.0, 400.0, 0.0, 112.0, 0.0, 85.49,
        21.49, 64.0, 48.0, 64.0, 464.0, 64.0, 490.51, 64.0, 512.0, 85.49, 512.0, 112.0, 512.0,
        400.0, 512.0, 426.51, 490.51, 448.0, 464.0, 448.0, 112.0, 120.0, 81.072, 120.0, 56.0,
        145.072, 56.0, 176.0, 56.0, 206.928, 81.072, 232.0, 112.0, 232.0, 142.928, 232.0, 168.0,
        206.928, 168.0, 176.0, 168.0, 145.072, 142.928, 120.0, 112.0, 120.0, 64.0, 384.0, 448.0,
        384.0, 448.0, 272.0, 360.485, 184.485, 355.799, 179.799, 348.201, 179.799, 343.514,
        184.485, 208.0, 320.0, 152.485, 264.485, 147.799, 259.799, 140.201, 259.799, 135.514,
        264.485, 64.0, 336.0, 64.0, 384.0,
    ],
};

const BAN: Artwork = Artwork {
    verbs: &[M, C, C, C, C, M, C, L, C, M, C, L, C],
    coords: &[
        256.0, 8.0, 119.034, 8.0, 8.0, 119.033, 8.0, 256.0, 8.0, 392.967, 119.034, 504.0, 256.0,
        504.0, 392.966, 504.0, 504.0, 392.966, 504.0, 256.0, 504.0, 119.034, 392.967, 8.0, 256.0,
        8.0, 386.108, 125.892, 451.556, 191.34, 456.108, 291.373, 406.785, 361.529, 150.47,
        105.216, 220.674, 55.86, 320.696, 60.481, 386.108, 125.892, 125.892, 386.108, 60.444,
        320.66, 55.892, 220.627, 105.215, 150.471, 361.53, 406.784, 291.327, 456.14, 191.304,
        451.52, 125.892, 386.108,
    ],
};
