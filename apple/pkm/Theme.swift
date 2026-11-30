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

    /// Where the chosen Theme's id is kept in the settings: per Device, like the Appearance.
    static let key = "theme"

    /// The default Theme. Its chrome keeps Excalidraw's hand-picked colours (see `Palette`); these
    /// are its page and text.
    static let excalidraw = Theme(
        id: "excalidraw", name: "Excalidraw",
        light: Variant(background: 0xFFFFFF, text: 0x1B1B1F), dark: Variant(background: 0x121212, text: 0xE3E3E8))

    /// Excalidraw, then the provided Themes.
    static let provided: [Theme] = [
        excalidraw,
        provided("Butter", light: (0xFFF8D6, 0x3B3200), dark: (0x2B2610, 0xF5ECC0)),
        provided("Amber", light: (0xFFE9C2, 0x3D2600), dark: (0x2E2110, 0xFBDFAE)),
        provided("Mint", light: (0xDFF5E8, 0x0F3D28), dark: (0x10261C, 0xC8ECD9)),
        provided("Peach", light: (0xFFE3D6, 0x4A1F10), dark: (0x2E1A14, 0xFBD5C3)),
        provided("Olive", light: (0xECEED3, 0x2E3310), dark: (0x22250F, 0xDFE3B8)),
        provided("Forest", light: (0xD5E8D9, 0x12301B), dark: (0x0F2216, 0xC1DFC8)),
        provided("Sky", light: (0xDCECFB, 0x0F2F52), dark: (0x101D2C, 0xC5DEF6)),
        provided("Aubergine", light: (0xEADCF0, 0x3A1646), dark: (0x231128, 0xE4C9EE)),
        provided("Gold", light: (0xF6E7B0, 0x3D2E00), dark: (0x2A2208, 0xF0DE9C)),
        provided("Lime", light: (0xE6F6C4, 0x263D05), dark: (0x1A2508, 0xD9EFAB)),
        provided("Orchid", light: (0xF6DCEF, 0x4A1240), dark: (0x2A1226, 0xF3CBE9)),
    ]

    private static func provided(_ name: String, light: (UInt32, UInt32), dark: (UInt32, UInt32)) -> Theme {
        Theme(
            id: name.lowercased(), name: name,
            light: Variant(background: light.0, text: light.1), dark: Variant(background: dark.0, text: dark.1))
    }

    /// The Theme with this id; Excalidraw for none or an unknown one.
    static func named(_ id: String?) -> Theme { provided.first { $0.id == id } ?? .excalidraw }

    /// The chosen Theme; Excalidraw until one is chosen, or when the stored one is unknown.
    static func chosen(in settings: UserDefaults = .standard) -> Theme { named(settings.string(forKey: key)) }
}
