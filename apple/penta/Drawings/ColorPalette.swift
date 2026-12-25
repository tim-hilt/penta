import Foundation

/// How the colour picker of the properties panel shows a colour. The palette
/// itself (`paletteGrid`, `paletteShades`, …) is the core's.
enum ColorPalette {
    /// The colour a swatch is drawn in: the colour itself, or in dark mode
    /// the core's display colour, as on the dark Canvas (ADR-0010). Only the
    /// drawing is affected; the chosen value and its spoken name stay `color`.
    static func displayColor(_ color: String, dark: Bool) -> String {
        dark ? darkModeColor(css: color) : color
    }

    /// What VoiceOver reads for a colour: its name in the palette, else its hex code.
    static func name(_ color: String) -> LocalizedStringResource {
        guard let found = paletteColorName(color: color) else { return "Colour \(color.lowercased())" }
        let name = LocalizedStringResource(String.LocalizationValue(found.name))
        guard let shade = found.shade else { return name }
        return "\(String(localized: name)), shade \(Int(shade))"
    }
}
