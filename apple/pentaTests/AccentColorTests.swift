import SwiftUI
import Testing

@testable import penta

/// The Accent Color as it is stored and picked.
@Suite struct AccentColorTests {
    @Test func itIsStoredAsTheWebDoes() {
        #expect(AccentColor(rgb: 0x0A336C).rawValue == "#0a336c")
        #expect(AccentColor(rawValue: "#0A336C") == AccentColor(rgb: 0x0A336C))
    }

    @Test(arguments: ["", "mint", "d6336c", "#fff", "#d6336g", "#d6336c80"])
    func anythingButAColourIsNone(stored: String) {
        #expect(AccentColor(rawValue: stored) == nil)
    }

    @Test func aPickedColourKeepsItsChannels() {
        let picked = Color(red: 1, green: 0.2, blue: 0)
        #expect(AccentColor(picked, in: EnvironmentValues()) == AccentColor(rgb: 0xFF3300))
    }
}
