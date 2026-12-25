import Foundation
import Testing

@testable import penta

/// User-facing text comes from the String Catalog: a key missing from it
/// falls back to the default value, which these tests catch.
@MainActor @Suite struct LocalizationTests {
    private let missing = "__missing__"

    private func isInCatalog(_ resource: LocalizedStringResource) -> Bool {
        Bundle.main.localizedString(forKey: resource.key, value: missing, table: nil) != missing
    }

    @Test func everyMenuCommandTitleIsInTheStringCatalog() {
        for entry in MenuShortcut.all {
            let title = CanvasCommands.title(entry.command)
            #expect(isInCatalog(title), "\(entry.command): \(title.key)")
        }
    }

    @Test func colourSwatchesHaveSpokenNamesInTheStringCatalog() {
        let colors = [ColorKind.stroke, .background].flatMap { paletteGrid(kind: $0) }
        for color in colors.flatMap({ [$0] + (paletteShades(color: $0) ?? []) }) {
            let name = ColorPalette.name(color)
            #expect(!name.key.hasPrefix("#"), "\(color) is read out as its hex value")
            #expect(isInCatalog(name), "\(color): \(name.key)")
            // "Red, shade 3": the hue is looked up on its own.
            if let hue = paletteColorName(color: color)?.name {
                #expect(isInCatalog(LocalizedStringResource(String.LocalizationValue(hue))), "\(hue)")
            }
        }
    }

    @Test func appearanceTitlesAreInTheStringCatalog() {
        for appearance in Appearance.allCases {
            #expect(isInCatalog(appearance.title), "\(appearance)")
        }
    }

    @Test func menuTitlesAreEnglish() {
        #expect(String(localized: CanvasCommands.title(.zoomToFit)) == "Zoom to Fit")
        #expect(String(localized: CanvasCommands.title(.setTool(.freedraw))) == "Draw")
    }
}
