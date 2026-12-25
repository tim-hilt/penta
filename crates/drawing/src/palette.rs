//! Excalidraw's colour palette (`COLOR_PALETTE`, open-color) as the colour
//! picker of the Properties panel offers it: top picks, a grid of colours, the
//! five shades of a colour, and any other colour as a hex code.

/// Which property a colour is picked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorKind {
    Stroke,
    Background,
}

/// What to call a colour of the palette, in English.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ColorName {
    /// `Red`, `Light red`.
    pub name: String,
    /// Which shade of `name` it is, 1 (lightest) to 5; none for the colours
    /// Excalidraw has a name of their own for.
    pub shade: Option<u8>,
}

impl std::fmt::Display for ColorName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.name)?;
        match self.shade {
            Some(shade) => write!(f, ", shade {shade}"),
            None => Ok(()),
        }
    }
}

/// A hue and its shades, light to dark (open-color 50/200/400/600/800).
type Hue = (&'static str, [&'static str; 5]);

const GRAY: Hue = (
    "Gray",
    ["#f8f9fa", "#e9ecef", "#ced4da", "#868e96", "#343a40"],
);
const RED: Hue = (
    "Red",
    ["#fff5f5", "#ffc9c9", "#ff8787", "#fa5252", "#e03131"],
);
const PINK: Hue = (
    "Pink",
    ["#fff0f6", "#fcc2d7", "#f783ac", "#e64980", "#c2255c"],
);
const GRAPE: Hue = (
    "Grape",
    ["#f8f0fc", "#eebefa", "#da77f2", "#be4bdb", "#9c36b5"],
);
const VIOLET: Hue = (
    "Violet",
    ["#f3f0ff", "#d0bfff", "#9775fa", "#7950f2", "#6741d9"],
);
const BLUE: Hue = (
    "Blue",
    ["#e7f5ff", "#a5d8ff", "#4dabf7", "#228be6", "#1971c2"],
);
const CYAN: Hue = (
    "Cyan",
    ["#e3fafc", "#99e9f2", "#3bc9db", "#15aabf", "#0c8599"],
);
const TEAL: Hue = (
    "Teal",
    ["#e6fcf5", "#96f2d7", "#38d9a9", "#12b886", "#099268"],
);
const GREEN: Hue = (
    "Green",
    ["#ebfbee", "#b2f2bb", "#69db7c", "#40c057", "#2f9e44"],
);
const YELLOW: Hue = (
    "Yellow",
    ["#fff9db", "#ffec99", "#ffd43b", "#fab005", "#f08c00"],
);
const ORANGE: Hue = (
    "Orange",
    ["#fff4e6", "#ffd8a8", "#ffa94d", "#fd7e14", "#e8590c"],
);
const BRONZE: Hue = (
    "Bronze",
    ["#f8f1ee", "#eaddd7", "#d2bab0", "#a18072", "#846358"],
);

const HUES: [Hue; 12] = [
    GRAY, RED, PINK, GRAPE, VIOLET, BLUE, CYAN, TEAL, GREEN, YELLOW, ORANGE, BRONZE,
];

/// The colours Excalidraw has a name of their own for.
const NAMED: [(&str, &str); 11] = [
    ("transparent", "Transparent"),
    ("#1e1e1e", "Black"),
    ("#ffffff", "White"),
    ("#e03131", "Red"),
    ("#2f9e44", "Green"),
    ("#1971c2", "Blue"),
    ("#f08c00", "Orange"),
    ("#ffc9c9", "Light red"),
    ("#b2f2bb", "Light green"),
    ("#a5d8ff", "Light blue"),
    ("#ffec99", "Light yellow"),
];

/// The five colours offered without opening the picker.
pub fn top_picks(kind: ColorKind) -> Vec<String> {
    match kind {
        ColorKind::Stroke => ["#1e1e1e", "#e03131", "#2f9e44", "#1971c2", "#f08c00"],
        ColorKind::Background => ["transparent", "#ffc9c9", "#b2f2bb", "#a5d8ff", "#ffec99"],
    }
    .map(str::to_owned)
    .to_vec()
}

/// The picker's grid, row by row (3 rows of 5), in Excalidraw's order.
pub fn grid(kind: ColorKind) -> Vec<String> {
    // Excalidraw's default shade: dark for strokes, light for backgrounds.
    let shade = match kind {
        ColorKind::Stroke => 4,
        ColorKind::Background => 1,
    };
    let hues =
        |hues: &[Hue]| -> Vec<&'static str> { hues.iter().map(|hue| hue.1[shade]).collect() };
    [
        vec!["transparent", "#ffffff"],
        hues(&[GRAY]),
        vec!["#1e1e1e"],
        hues(&[
            BRONZE, CYAN, BLUE, VIOLET, GRAPE, PINK, GREEN, TEAL, YELLOW, ORANGE, RED,
        ]),
    ]
    .concat()
    .into_iter()
    .map(str::to_owned)
    .collect()
}

/// The hue `color` (in lower case) is a shade of, and which, from 0.
fn hue_of(color: &str) -> Option<(Hue, usize)> {
    HUES.iter()
        .find_map(|hue| Some((*hue, hue.1.iter().position(|shade| *shade == color)?)))
}

/// The five shades of the hue `color` belongs to, light to dark; none for any
/// other colour (black, white, transparent, a custom hex code).
pub fn shades(color: &str) -> Option<Vec<String>> {
    let ((_, shades), _) = hue_of(&color.to_ascii_lowercase())?;
    Some(shades.map(str::to_owned).to_vec())
}

/// What to call `color`; none for one outside the palette.
pub fn name(color: &str) -> Option<ColorName> {
    let color = color.to_ascii_lowercase();
    if let Some((_, name)) = NAMED.iter().find(|(named, _)| *named == color) {
        return Some(ColorName {
            name: (*name).to_owned(),
            shade: None,
        });
    }
    hue_of(&color).map(|((name, _), shade)| ColorName {
        name: name.to_owned(),
        shade: Some(shade as u8 + 1),
    })
}

/// The colour a typed hex code stands for, its `#` optional; none if it isn't
/// 3, 4, 6 or 8 hex digits (Excalidraw's rule).
pub fn from_hex(input: &str) -> Option<String> {
    let input = input.trim().to_ascii_lowercase();
    let digits = input.strip_prefix('#').unwrap_or(&input);
    (matches!(digits.len(), 3 | 4 | 6 | 8) && digits.bytes().all(|b| b.is_ascii_hexdigit()))
        .then(|| format!("#{digits}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_stroke_grid_is_excalidraws_fifteen_colours_in_the_dark_shade() {
        assert_eq!(
            grid(ColorKind::Stroke),
            [
                ["transparent", "#ffffff", "#343a40", "#1e1e1e", "#846358"],
                ["#0c8599", "#1971c2", "#6741d9", "#9c36b5", "#c2255c"],
                ["#2f9e44", "#099268", "#f08c00", "#e8590c", "#e03131"],
            ]
            .concat()
        );
    }

    #[test]
    fn the_background_grid_uses_the_light_shade() {
        let grid = grid(ColorKind::Background);
        assert_eq!(grid.len(), 15);
        assert_eq!(
            (grid[0].as_str(), grid[2].as_str()),
            ("transparent", "#e9ecef")
        );
        assert_eq!(grid[14], "#ffc9c9");
    }

    #[test]
    fn every_top_pick_is_in_its_grid() {
        for kind in [ColorKind::Stroke, ColorKind::Background] {
            let grid = grid(kind);
            assert!(top_picks(kind).iter().all(|pick| grid.contains(pick)));
        }
    }

    #[test]
    fn a_palette_colour_has_its_five_shades_and_others_none() {
        let red = ["#fff5f5", "#ffc9c9", "#ff8787", "#fa5252", "#e03131"];
        assert_eq!(shades("#e03131").unwrap(), red);
        assert_eq!(shades("#FF8787").unwrap(), red);
        for other in ["#123456", "transparent", "#ffffff", ""] {
            assert_eq!(shades(other), None, "{other}");
        }
    }

    #[test]
    fn hex_input_is_normalised_like_excalidraw() {
        for (typed, color) in [
            ("E03131", "#e03131"),
            (" #E03131 ", "#e03131"),
            ("f00", "#f00"),
            ("f008", "#f008"),
            ("ff000080", "#ff000080"),
        ] {
            assert_eq!(from_hex(typed).as_deref(), Some(color), "{typed}");
        }
        for typed in ["", "ff", "fffff", "gggggg", "#1234567", "##fff", "äöü"] {
            assert_eq!(from_hex(typed), None, "{typed}");
        }
    }

    #[test]
    fn every_palette_colour_has_a_name() {
        let said = |color| name(color).map(|n| n.to_string());
        for color in [ColorKind::Stroke, ColorKind::Background]
            .map(grid)
            .concat()
        {
            for shade in shades(&color).unwrap_or(vec![color]) {
                assert!(name(&shade).is_some(), "{shade}");
            }
        }
        assert_eq!(said("#1E1E1E").as_deref(), Some("Black"));
        assert_eq!(said("#ff8787").as_deref(), Some("Red, shade 3"));
        assert_eq!(said("#123456"), None);
    }
}
