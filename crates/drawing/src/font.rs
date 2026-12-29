//! The Font of a text: which of the three looks it is set in, however
//! Excalidraw numbers its font families.

/// The look of a text (ADR-0048). Clients set each in a font of their own;
/// the file keeps the Excalidraw `fontFamily` it was saved with.
#[repr(u32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Font {
    /// Excalifont, and the nearest Font for the families of no other.
    #[default]
    HandDrawn = 0,
    /// The sans font of the app.
    Normal = 1,
    /// A monospaced font.
    Code = 2,
}

impl Font {
    /// The Font of Excalidraw's `fontFamily` number: Helvetica (2), Nunito
    /// (6), Lilita One (7), Liberation Sans (9) and Assistant (10) are
    /// Normal, Cascadia (3) and Comic Shanns (8) Code, all others
    /// Hand-drawn.
    pub(crate) fn of_family(family: u32) -> Self {
        match family {
            2 | 6 | 7 | 9 | 10 => Self::Normal,
            3 | 8 => Self::Code,
            _ => Self::HandDrawn,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Font;

    #[test]
    fn every_known_family_has_its_font() {
        let fonts: Vec<_> = (1..=10).map(Font::of_family).collect();
        use Font::{Code, HandDrawn, Normal};
        assert_eq!(
            fonts,
            [
                HandDrawn, Normal, Code, HandDrawn, HandDrawn, Normal, Normal, Code, Normal, Normal
            ]
        );
    }

    #[test]
    fn unknown_families_are_hand_drawn() {
        for family in [0, 11, 100, u32::MAX] {
            assert_eq!(Font::of_family(family), Font::HandDrawn, "{family}");
        }
    }
}
