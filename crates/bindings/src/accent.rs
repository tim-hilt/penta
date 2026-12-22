//! The Accent Color's surface of the UniFFI library; see `penta_base::accent`.

use penta_base::accent;

/// The Accent Color as Light or Dark mode shows it, as `0xRRGGBB`; see [`accent::Shades`].
#[derive(uniffi::Record)]
pub struct AccentShades {
    pub accent: u32,
    pub checked_fill: u32,
    pub checked_ink: u32,
    pub divider: u32,
}

/// The shades of `accent` (`0xRRGGBB`), adjusted to read well in Dark or Light mode.
#[uniffi::export]
pub fn accent_shades(accent: u32, dark: bool) -> AccentShades {
    let shades = accent::shades(accent, dark);
    AccentShades {
        accent: shades.accent,
        checked_fill: shades.checked_fill,
        checked_ink: shades.checked_ink,
        divider: shades.divider,
    }
}

/// The Accent Color until the user picks one, as `0xRRGGBB`.
#[uniffi::export]
pub fn default_accent() -> u32 {
    accent::DEFAULT
}
