//! The Accent Color (ADR-0047): the user picks one colour, and the shades the
//! chrome shows it in are derived here for Light and for Dark mode, the same on
//! every client. Colours are `0xRRGGBB`.

/// Forest green, the Accent Color until the user picks one.
pub const DEFAULT: u32 = 0x2D6A4F;

/// [`DEFAULT`], for the bindings, which call functions.
pub fn default_accent() -> u32 {
    DEFAULT
}

/// The Accent Color as one mode shows it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Shades {
    /// The accent itself, readable as text on every surface of the mode.
    pub accent: u32,
    /// The fill of checked controls: a tint of the accent.
    pub checked_fill: u32,
    /// Text and symbols on `checked_fill`.
    pub checked_ink: u32,
    /// The divider between groups of controls.
    pub divider: u32,
}

/// The shades of `accent` in Dark or Light mode. The hue stays; the lightness
/// moves only as far as it must to read well. The default's are hand-picked.
pub fn shades(accent: u32, dark: bool) -> Shades {
    match (accent, dark) {
        (DEFAULT, false) => Shades {
            accent: DEFAULT,
            checked_fill: 0xD8F3DC,
            checked_ink: 0x081C15,
            divider: 0xEEF6F0,
        },
        (DEFAULT, true) => Shades {
            accent: 0x74C69D,
            checked_fill: 0x1B4332,
            checked_ink: 0xD8F3DC,
            divider: DARK_DIVIDER,
        },
        (_, false) => {
            let accent = readable(accent, LIGHT_SURFACE, -LIGHTNESS_STEP);
            Shades {
                accent,
                checked_fill: mix(0xFFFFFF, accent, 0.2),
                checked_ink: 0x1B1B1F,
                divider: mix(0xFFFFFF, accent, 0.08),
            }
        }
        (_, true) => {
            let accent = readable(accent, DARK_SURFACE, LIGHTNESS_STEP);
            Shades {
                accent,
                checked_fill: mix(0x232329, accent, 0.25),
                checked_ink: 0xE3E3E8,
                divider: DARK_DIVIDER,
            }
        }
    }
}

/// The surface of each mode the accent stands out least on: iOS's grouped page
/// and its raised sheet.
const LIGHT_SURFACE: u32 = 0xF2F2F7;
const DARK_SURFACE: u32 = 0x2C2C2E;
const DARK_DIVIDER: u32 = 0x46464F;

/// The contrast WCAG asks of text.
const MINIMUM_CONTRAST: f64 = 4.5;
const LIGHTNESS_STEP: f64 = 0.01;

/// `color`, its HSL lightness moved by `step` until it reads well on `surface`.
/// Black and white do on the surface they are moved away from, so it ends.
fn readable(color: u32, surface: u32, step: f64) -> u32 {
    let (hue_and_saturation, mut lightness) = to_hsl(color);
    let mut shown = color;
    while contrast(shown, surface) < MINIMUM_CONTRAST {
        lightness = (lightness + step).clamp(0.0, 1.0);
        shown = from_hsl(hue_and_saturation, lightness);
    }
    shown
}

/// The red, green and blue of `color`, 0 to 1.
fn channels(color: u32) -> [f64; 3] {
    [16, 8, 0].map(|shift| f64::from(color >> shift & 0xFF) / 255.0)
}

fn from_channels(channels: [f64; 3]) -> u32 {
    (channels.into_iter()).fold(0, |rgb, c| rgb << 8 | (c * 255.0).round() as u32)
}

/// `color` as ((hue 0 to 6, saturation), lightness).
fn to_hsl(color: u32) -> ((f64, f64), f64) {
    let [r, g, b] = channels(color);
    let (max, min) = (r.max(g).max(b), r.min(g).min(b));
    let (chroma, lightness) = (max - min, (max + min) / 2.0);
    if chroma == 0.0 {
        return ((0.0, 0.0), lightness);
    }
    let hue = if max == r {
        ((g - b) / chroma).rem_euclid(6.0)
    } else if max == g {
        (b - r) / chroma + 2.0
    } else {
        (r - g) / chroma + 4.0
    };
    let saturation = chroma / (1.0 - (2.0 * lightness - 1.0).abs());
    ((hue, saturation), lightness)
}

fn from_hsl((hue, saturation): (f64, f64), lightness: f64) -> u32 {
    let reach = saturation * lightness.min(1.0 - lightness);
    from_channels([0.0, 8.0, 4.0].map(|offset| {
        let k = (offset + hue * 2.0) % 12.0;
        lightness - reach * (k - 3.0).min(9.0 - k).clamp(-1.0, 1.0)
    }))
}

/// `from` with `amount` (0 to 1) of `to` mixed in.
fn mix(from: u32, to: u32, amount: f64) -> u32 {
    let (from, to) = (channels(from), channels(to));
    from_channels([0, 1, 2].map(|i| from[i] + (to[i] - from[i]) * amount))
}

/// The WCAG contrast ratio of two colours, 1 to 21.
fn contrast(a: u32, b: u32) -> f64 {
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

fn luminance(color: u32) -> f64 {
    let [r, g, b] = channels(color).map(|c| {
        if c <= 0.03928 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    });
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The page and the grouped page in Light mode, the page and the lightest sheet in Dark mode.
    const LIGHT_SURFACES: [u32; 2] = [0xFFFFFF, 0xF2F2F7];
    const DARK_SURFACES: [u32; 2] = [0x121212, 0x2C2C2E];

    /// Every colour with channels from a coarse grid, greys and extremes included.
    fn picks() -> impl Iterator<Item = u32> {
        let steps = [0x00, 0x33, 0x66, 0x99, 0xCC, 0xFF];
        (steps.into_iter())
            .flat_map(move |r| steps.map(|g| (r, g)))
            .flat_map(move |(r, g)| steps.map(|b| r << 16 | g << 8 | b))
    }

    #[test]
    fn contrast_is_the_wcag_ratio() {
        assert!((contrast(0x000000, 0xFFFFFF) - 21.0).abs() < 0.001);
        assert!((contrast(0x777777, 0xFFFFFF) - 4.48).abs() < 0.01);
    }

    #[test]
    fn any_accent_is_readable_in_both_modes() {
        for pick in picks() {
            for (dark, surfaces) in [(false, LIGHT_SURFACES), (true, DARK_SURFACES)] {
                let shades = shades(pick, dark);
                for surface in surfaces {
                    let ratio = contrast(shades.accent, surface);
                    assert!(ratio >= 4.5, "{pick:06x} on {surface:06x}: {ratio}");
                }
                let ratio = contrast(shades.checked_ink, shades.checked_fill);
                assert!(ratio >= 4.5, "{pick:06x} checked, dark {dark}: {ratio}");
            }
        }
    }

    #[test]
    fn an_accent_that_reads_well_already_is_kept() {
        assert_eq!(shades(0x0000CC, false).accent, 0x0000CC);
        assert_eq!(shades(0xFFCC00, true).accent, 0xFFCC00);
    }

    #[test]
    fn a_light_accent_darkens_in_light_mode_and_a_dark_one_lightens_in_dark_mode() {
        // Pure yellow and blue keep their hue: equal red and green, equal red and green under blue.
        let yellow = shades(0xFFFF00, false).accent;
        assert_eq!((yellow >> 16, yellow & 0xFF), (yellow >> 8 & 0xFF, 0));
        let blue = shades(0x0000CC, true).accent;
        assert_eq!((blue >> 16, blue & 0xFF), (blue >> 8 & 0xFF, 0xFF));
        // Greys stay grey.
        let grey = shades(0x000000, true).accent;
        assert_eq!((grey >> 16, grey >> 8 & 0xFF), (grey & 0xFF, grey & 0xFF));
    }

    #[test]
    fn the_default_keeps_its_hand_picked_shades() {
        let light = shades(DEFAULT, false);
        assert_eq!((light.accent, light.checked_fill), (0x2D6A4F, 0xD8F3DC));
        let dark = shades(DEFAULT, true);
        assert_eq!((dark.accent, dark.checked_fill), (0x74C69D, 0x1B4332));
    }
}
