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

    /// The `fontFamily` written for this Font: Excalifont (5), Nunito (6)
    /// or Comic Shanns (8), the ones Excalidraw's own font picker offers.
    pub(crate) fn family(self) -> u32 {
        match self {
            Self::HandDrawn => 5,
            Self::Normal => 6,
            Self::Code => 8,
        }
    }

    /// The `lineHeight` of a text set in this Font.
    pub(crate) fn line_height(self) -> f64 {
        line_height_of_family(self.family())
    }
}

/// `FONT_METADATA[family].metrics.lineHeight`; unknown families use
/// Excalifont's.
pub(crate) fn line_height_of_family(family: u32) -> f64 {
    match family {
        2 | 7 | 9 => 1.15, // Helvetica, Lilita One, Liberation Sans
        3 => 1.2,          // Cascadia
        _ => 1.25,         // Excalifont, Virgil, Nunito, Comic Shanns, Assistant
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
    fn each_font_writes_a_family_that_reads_back_as_itself() {
        use Font::{Code, HandDrawn, Normal};
        for font in [HandDrawn, Normal, Code] {
            assert_eq!(Font::of_family(font.family()), font);
        }
        assert_eq!([HandDrawn, Normal, Code].map(Font::family), [5, 6, 8]);
    }

    #[test]
    fn line_heights_are_those_of_excalidraws_fonts() {
        assert_eq!(
            [2, 3, 5, 6, 7, 8, 9, 10, 99].map(super::line_height_of_family),
            [1.15, 1.2, 1.25, 1.25, 1.15, 1.25, 1.15, 1.25, 1.25]
        );
    }

    #[test]
    fn unknown_families_are_hand_drawn() {
        for family in [0, 11, 100, u32::MAX] {
            assert_eq!(Font::of_family(family), Font::HandDrawn, "{family}");
        }
    }
}
