import Foundation
import Testing

@testable import pkm

/// The Themes and their derived steps: the same values as the web tests (`Theme.test.ts`).
@Suite struct ThemeTests {
    @Test func mixesTextIntoTheBackgroundByTheFixedPercentages() {
        let steps = Variant(background: 0xFFFFFF, text: 0x000000).steps
        #expect(steps.page == 0xFFFFFF)
        #expect(steps.island == 0xF0F0F0)
        #expect(steps.control == 0xE6E6E6)
        #expect(steps.divider == 0xD6D6D6)
        #expect(steps.checked == 0xCCCCCC)
        #expect(steps.secondary == 0x666666)
    }

    @Test func mixesInColourRoundingEachChannel() {
        #expect(Variant.mix(0x0A141E, 0xFFFFFF, 0.2) == 0x3B434B)
    }

    @Test func derivesButterToTheSameValuesAsTheWeb() {
        let light = Theme.named("butter").light.steps
        #expect(
            [light.island, light.control, light.divider, light.checked, light.secondary]
                == [0xF3ECC9, 0xEBE4C1, 0xE0D8B4, 0xD8D0AB, 0x898156])
        let dark = Theme.named("butter").dark.steps
        #expect(
            [dark.island, dark.control, dark.divider, dark.checked, dark.secondary]
                == [0x37321B, 0x3F3A22, 0x4B462C, 0x534E33, 0xA49D7A])
    }

    @Test func offersExcalidrawFirstThenTheElevenProvidedOnes() {
        #expect(
            Theme.provided.map(\.name) == [
                "Excalidraw", "Butter", "Amber", "Mint", "Peach", "Olive", "Forest", "Sky", "Aubergine", "Gold",
                "Lime", "Orchid",
            ])
        #expect(Set(Theme.provided.map(\.id)).count == Theme.provided.count)
    }

    @Test func anUnknownIdIsExcalidraw() {
        #expect(Theme.named("mint").name == "Mint")
        #expect(Theme.named("gone") == .excalidraw)
        #expect(Theme.named(nil) == .excalidraw)
    }

    @Test func theChosenThemeIsKeptPerDeviceAndDefaultsToExcalidraw() {
        let settings = UserDefaults.isolated()
        #expect(Theme.chosen(in: settings) == .excalidraw)
        settings.set("sky", forKey: Theme.key)
        #expect(Theme.chosen(in: settings).name == "Sky")
        settings.set("deleted", forKey: Theme.key)
        #expect(Theme.chosen(in: settings) == .excalidraw)
    }
}
