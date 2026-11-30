import Foundation

/// A Theme's two colours in one mode, as `0xRRGGBB`.
struct Variant: Equatable {
    var background: UInt32
    var text: UInt32

    /// The steps derived from the two colours (ADR-0038).
    var steps: Steps {
        Steps(
            page: background,
            island: mixed(Self.percent.island), control: mixed(Self.percent.control),
            divider: mixed(Self.percent.divider), checked: mixed(Self.percent.checked),
            secondary: mixed(Self.percent.secondary))
    }

    /// How much text each step takes. The one definition on this side, mirrored by `percent` in the
    /// web's `Theme.ts`: change both together.
    private static let percent = (island: 0.06, control: 0.10, divider: 0.16, checked: 0.20, secondary: 0.60)

    private func mixed(_ amount: Double) -> UInt32 { Self.mix(background, text, amount) }

    /// `background` with `amount` (0...1) of `text` mixed in, each channel rounded.
    static func mix(_ background: UInt32, _ text: UInt32, _ amount: Double) -> UInt32 {
        [16, 8, 0].reduce(0) { rgb, shift in
            let from = Double(background >> shift & 0xFF)
            let to = Double(text >> shift & 0xFF)
            return rgb << 8 | UInt32((from + (to - from) * amount).rounded())
        }
    }
}

/// The colours derived from a `Variant`, as `0xRRGGBB`.
struct Steps: Equatable {
    /// The page itself.
    var page: UInt32
    /// Islands and sheets.
    var island: UInt32
    /// Control fills.
    var control: UInt32
    /// Dividers and borders.
    var divider: UInt32
    /// Checked and selected fills.
    var checked: UInt32
    /// Secondary text and markers.
    var secondary: UInt32
}

/// A Theme: a background and a text colour for Light and for Dark mode; the rest of the chrome is
/// derived from them (ADR-0038). The same Themes as the web's `Theme.ts`.
struct Theme: Identifiable, Equatable {
    var id: String
    var name: String
    var light: Variant
    var dark: Variant

    /// Where the chosen Theme's id is kept in `UserDefaults.look`: per Device, like the Appearance;
    /// `ThemeStore.applied` makes it a Theme.
    static let key = "theme"

    /// The default Theme. Its chrome keeps Excalidraw's hand-picked colours (see `Palette`); these
    /// are its page and text.
    static let excalidraw = Theme(
        id: "excalidraw", name: "Excalidraw",
        light: Variant(background: 0xFFFFFF, text: 0x1B1B1F), dark: Variant(background: 0x121212, text: 0xE3E3E8))

    /// Excalidraw, then the provided Themes.
    static let provided: [Theme] = [
        excalidraw,
        provided("Butter", light: (0xE8DE94, 0x23505A), dark: (0x2B5F67, 0xF4E66A)),
        provided("Amber", light: (0xEB9F66, 0x14213D), dark: (0x14213D, 0xFCA311)),
        provided("Mint", light: (0xB3E6CB, 0x1D2B2A), dark: (0x1F2428, 0x7EE8B0)),
        provided("Peach", light: (0xF3C0AF, 0x3B2A4A), dark: (0x3B2A4A, 0xFFB48A)),
        provided("Olive", light: (0xD7DCA8, 0x2F3E24), dark: (0x3A4A2F, 0xF2E9C9)),
        provided("Forest", light: (0xF4EFE3, 0x2D4A3E), dark: (0x243B32, 0xDAD4C0)),
        provided("Sky", light: (0xBFE3EE, 0x123F4A), dark: (0x17434A, 0xC6DCDE)),
        provided("Aubergine", light: (0xE0D0EE, 0x34204A), dark: (0x31223E, 0xE2D7D2)),
        provided("Gold", light: (0xD3BD5E, 0x0A2A0A), dark: (0x002400, 0xDB9C00)),
        provided("Lime", light: (0xC5E88A, 0x4F1A85), dark: (0x4B1A7C, 0xB4E35A)),
        provided("Orchid", light: (0xE3B7E1, 0x2A0A33), dark: (0x100017, 0xD680D4)),
    ]

    private static func provided(_ name: String, light: (UInt32, UInt32), dark: (UInt32, UInt32)) -> Theme {
        Theme(
            id: name.lowercased(), name: name,
            light: Variant(background: light.0, text: light.1), dark: Variant(background: dark.0, text: dark.1))
    }
}
