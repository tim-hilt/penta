import SwiftUI
import Testing

@testable import penta

#if canImport(UIKit)
    import UIKit
#else
    import AppKit
#endif

/// The chrome's colours in the two appearances, with the default Accent Color and a picked one.
@Suite struct PaletteTests {
    private let green = Palette(.default)

    @Test func theIslandIsWhiteInLightAndDarkGreyInDark() {
        #expect(rgb(green.island, dark: false) == [0xFF, 0xFF, 0xFF])
        #expect(rgb(green.island, dark: true) == [0x23, 0x23, 0x29])
    }

    @Test func checkedControlsAreTintedGreenByDefault() {
        #expect(rgb(green.checkedFill, dark: false) == [0xD8, 0xF3, 0xDC])
        #expect(rgb(green.checkedGlyph, dark: false) == [0x08, 0x1C, 0x15])
        #expect(rgb(green.checkedFill, dark: true) == [0x1B, 0x43, 0x32])
        #expect(rgb(green.checkedGlyph, dark: true) == [0xD8, 0xF3, 0xDC])
    }

    @Test(arguments: [false, true]) func theDefaultAccentIsTheAssetCatalogs(dark: Bool) {
        #expect(rgb(green.accent, dark: dark) == (dark ? [0x74, 0xC6, 0x9D] : [0x2D, 0x6A, 0x4F]))
        #expect(rgb(catalogAccent, dark: dark) == rgb(green.accent, dark: dark))
    }

    @Test func aPickedAccentIsAdjustedOnlyInTheModeItWouldNotReadWellIn() {
        let yellow = Palette(AccentColor(rgb: 0xFFD43B))
        #expect(rgb(yellow.accent, dark: true) == [0xFF, 0xD4, 0x3B])
        #expect(rgb(yellow.accent, dark: false) != [0xFF, 0xD4, 0x3B])
        let navy = Palette(AccentColor(rgb: 0x1B2A6B))
        #expect(rgb(navy.accent, dark: false) == [0x1B, 0x2A, 0x6B])
        #expect(rgb(navy.accent, dark: true) != [0x1B, 0x2A, 0x6B])
    }

    /// The asset catalog's `AccentColor`; `Color.accentColor` resolves to the system blue outside a view on iOS 26.
    private var catalogAccent: Color {
        #if canImport(UIKit)
            Color(uiColor: UIColor(named: "AccentColor")!)
        #else
            Color.accentColor
        #endif
    }

    /// `color` as the given appearance resolves it, as RGB bytes.
    private func rgb(_ color: Color, dark: Bool) -> [Int] {
        #if canImport(UIKit)
            let resolved = UIColor(color).resolvedColor(
                with: UITraitCollection(userInterfaceStyle: dark ? .dark : .light))
            var (r, g, b, a) = (CGFloat(0), CGFloat(0), CGFloat(0), CGFloat(0))
            resolved.getRed(&r, green: &g, blue: &b, alpha: &a)
        #else
            var (r, g, b) = (CGFloat(0), CGFloat(0), CGFloat(0))
            NSAppearance(named: dark ? .darkAqua : .aqua)!.performAsCurrentDrawingAppearance {
                let c = NSColor(color).usingColorSpace(.sRGB)!
                r = c.redComponent
                g = c.greenComponent
                b = c.blueComponent
            }
        #endif
        return [r, g, b].map { Int(($0 * 255).rounded()) }
    }
}
