import SwiftUI

#if canImport(UIKit)
    import UIKit
#else
    import AppKit
#endif

/// The chrome's colours, each following Light and Dark mode on its own, so a change of appearance
/// needs no code: neutral ones, and the shades of the Accent Color that read well in each mode
/// (ADR-0047). Views read it from the environment (`\.palette`); the app sets it (`appliesAccentColor`).
struct Palette {
    let accent: Color
    /// Fill of a checked tool or option: `--color-surface-primary-container`.
    let checkedFill: Color
    /// Checked tool glyph: `--color-on-primary-container`.
    let checkedGlyph: Color
    /// Divider between tool groups.
    let divider: Color
    /// Island and sheet surface: `--island-bg-color`.
    let island = Color(light: 0xFFFFFF, dark: 0x232329)
    /// Grey control group fill: `--color-surface-low`.
    let controlFill = Color(light: 0xECECF4, dark: 0x232329)
    /// Colour picker panel: `--color-surface-mid`.
    let pickerPanel = Color(light: 0xF7F7F7, dark: 0x18181B)
    /// Text field fill and border: `--input-bg-color`, `--input-border-color`.
    let inputFill = Color(light: 0xFFFFFF, dark: 0x121212)
    let inputBorder = Color(light: 0xEBEBEB, dark: 0x2E2E2E)
    /// Checkerboard behind transparent swatches.
    let checkerboard = Color(light: 0xFFFFFF, dark: 0x232329)

    init(_ color: AccentColor) {
        let light = accentShades(accent: color.rgb, dark: false)
        let dark = accentShades(accent: color.rgb, dark: true)
        accent = Color(light: light.accent, dark: dark.accent)
        checkedFill = Color(light: light.checkedFill, dark: dark.checkedFill)
        checkedGlyph = Color(light: light.checkedInk, dark: dark.checkedInk)
        divider = Color(light: light.divider, dark: dark.divider)
    }
}

extension EnvironmentValues {
    /// The chrome's colours; the default Accent Color's until the app sets the picked one's.
    @Entry var palette = Palette(.default)
}

extension View {
    /// Shows the view and everything in it, sheets included, in `palette`, its accent as the tint.
    func palette(_ palette: Palette) -> some View { environment(\.palette, palette).tint(palette.accent) }
}

extension Color {
    /// The colour that is `light` in Light and `dark` in Dark mode, both `0xRRGGBB`.
    fileprivate init(light: UInt32, dark: UInt32) {
        #if canImport(UIKit)
            self.init(UIColor { UIColor(hex: $0.userInterfaceStyle == .dark ? dark : light) })
        #else
            self.init(
                NSColor(name: nil) {
                    NSColor(hex: $0.bestMatch(from: [.darkAqua, .aqua]) == .darkAqua ? dark : light)
                })
        #endif
    }
}

extension PlatformColor {
    fileprivate convenience init(hex: UInt32) {
        self.init(
            red: CGFloat(hex >> 16 & 0xFF) / 255, green: CGFloat(hex >> 8 & 0xFF) / 255,
            blue: CGFloat(hex & 0xFF) / 255, alpha: 1)
    }
}
