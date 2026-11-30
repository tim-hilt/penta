import SwiftUI
import Testing

@testable import pkm

#if canImport(UIKit)
    import UIKit
#else
    import AppKit
#endif

/// The chrome's colours under a Theme in the two appearances: Excalidraw's light values stay as
/// they were, Dark mode uses its dark theme's; the other Themes derive them from their two colours.
@Suite struct PaletteTests {
    private let excalidraw = Palette(.excalidraw)

    @Test func theIslandIsWhiteInLightAndExcalidrawsDarkGreyInDark() {
        #expect(rgb(excalidraw.island, dark: false) == [0xFF, 0xFF, 0xFF])
        #expect(rgb(excalidraw.island, dark: true) == [0x23, 0x23, 0x29])
    }

    @Test func checkedControlsKeepTheirLightColoursAndUseTheDarkAccentInDark() {
        #expect(rgb(excalidraw.checkedFill, dark: false) == [0xE0, 0xDF, 0xFF])
        #expect(rgb(excalidraw.checkedGlyph, dark: false) == [0x03, 0x00, 0x64])
        #expect(rgb(excalidraw.checkedFill, dark: true) == [0x40, 0x3E, 0x6A])
        #expect(rgb(excalidraw.checkedGlyph, dark: true) == [0xE0, 0xDF, 0xFF])
    }

    @Test func theAccentIsExcalidrawsPurpleInBothAppearances() {
        #expect(rgb(Color.accentColor, dark: false) == [0x69, 0x65, 0xDB])
        #expect(rgb(Color.accentColor, dark: true) == [0xA8, 0xA5, 0xFF])
    }

    @Test func excalidrawLeavesPageTextAndAccentToTheSystem() {
        #expect(!excalidraw.isThemed)
        #expect(rgb(excalidraw.accent, dark: false) == [0x69, 0x65, 0xDB])
    }

    @Test func aThemeColoursTheChromeFromItsTwoColoursInEachMode() {
        let butter = Palette(.named("butter"))
        #expect(butter.isThemed)
        #expect(rgb(butter.page, dark: false) == [0xFF, 0xF8, 0xD6])
        #expect(rgb(butter.island, dark: false) == [0xF3, 0xEC, 0xC9])
        #expect(rgb(butter.island, dark: true) == [0x37, 0x32, 0x1B])
        #expect(rgb(butter.secondary, dark: false) == [0x89, 0x81, 0x56])
    }

    @Test func aThemesAccentIsItsTextAndOnTheAccentIsItsBackground() {
        let butter = Palette(.named("butter"))
        #expect(rgb(butter.accent, dark: false) == [0x3B, 0x32, 0x00])
        #expect(rgb(butter.accent, dark: true) == [0xF5, 0xEC, 0xC0])
        #expect(rgb(butter.checkedGlyph, dark: true) == [0xF5, 0xEC, 0xC0])
    }

    @Test func aThemesTextSurfacesTakeItsTextSecondaryAndControlFill() {
        let colors = Palette(.named("butter")).textColors
        #expect(rgb(colors.text, dark: false) == [0x3B, 0x32, 0x00])
        #expect(rgb(colors.secondary, dark: false) == [0x89, 0x81, 0x56])
        #expect(rgb(colors.fence, dark: true) == rgb(Palette(.named("butter")).controlFill, dark: true))
    }

    @Test func excalidrawsTextSurfacesStayWithTheSystem() {
        #expect(Palette(.excalidraw).textColors == .system)
        #expect(Palette(.named("butter")).textColors != .system)
        #expect(Palette(.named("butter")).textColors == Palette(.named("butter")).textColors)
    }

    private func rgb(_ color: PlatformColor, dark: Bool) -> [Int] { rgb(Color(color), dark: dark) }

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
