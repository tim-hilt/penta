import Foundation
import SwiftUI
import Testing

@testable import pkm

/// The Custom Themes: saving, unique names, Duplicate, Delete, the file shared with the web and Sync.
@MainActor @Suite struct ThemeStoreTests {
    private func store() -> (ThemeStore, URL) {
        let folder = FileManager.default.temporaryDirectory.appending(path: "pkm.themes.test.\(UUID().uuidString)")
        return (ThemeStore(directory: folder), folder)
    }

    @Test func aDraftIsACopyNamedAfterItsOriginalAndIsNotStoredUntilSaved() {
        let (store, _) = store()
        let draft = store.draft(copying: Theme.named("mint"))
        #expect(draft.name == "Mint copy")
        #expect(draft.light == Theme.named("mint").light)
        #expect(draft.id != "mint")
        #expect(store.custom.isEmpty)
    }

    @Test func aSavedThemeSurvivesAReopen() {
        let (store, folder) = store()
        let saved = store.save(store.draft(copying: .excalidraw))
        #expect(ThemeStore(directory: folder).custom == [saved])
        #expect(store.find(saved.id) == saved)
    }

    @Test func namesAreTrimmedAndBlankOnesBecomeTheme() {
        let (store, _) = store()
        #expect(store.save(Theme(id: "custom-a", name: "  Dusk  ", light: .black, dark: .black)).name == "Dusk")
        #expect(store.save(Theme(id: "custom-b", name: "   ", light: .black, dark: .black)).name == "Theme")
    }

    @Test func aTakenNameGetsANumberFromTwoAgainstProvidedAndCustomNamesIgnoringCase() {
        let (store, _) = store()
        #expect(store.save(Theme(id: "custom-a", name: "mint", light: .black, dark: .black)).name == "mint 2")
        #expect(store.save(Theme(id: "custom-b", name: "Mint 2", light: .black, dark: .black)).name == "Mint 2 2")
        #expect(store.save(Theme(id: "custom-a", name: "mint", light: .black, dark: .black)).name == "mint 2")
    }

    @Test func noOrAnUnknownChoiceIsExcalidraw() {
        let (store, _) = store()
        #expect(store.applied(nil) == .excalidraw)
        #expect(store.applied("gone") == .excalidraw)
        #expect(store.applied("mint").name == "Mint")
    }

    @Test func removingDeletesACustomThemeOnlyAndTheChosenOneFallsBackToExcalidraw() {
        let (store, folder) = store()
        let saved = store.save(store.draft(copying: Theme.named("sky")))
        #expect(store.applied(saved.id) == saved)
        store.remove(saved.id)
        store.remove("sky")
        #expect(store.custom.isEmpty)
        #expect(ThemeStore(directory: folder).custom.isEmpty)
        #expect(store.applied(saved.id) == .excalidraw)
        #expect(store.applied("sky") == Theme.named("sky"))
    }

    @Test func aPreviewStandsInForTheChosenThemeUntilCleared() {
        let (store, _) = store()
        var edited = store.draft(copying: .excalidraw)
        edited.light.background = 0x123456
        store.preview = edited
        #expect(store.applied("sky") == edited)
        #expect(store.custom.isEmpty)
        store.preview = nil
        #expect(store.applied("sky") == Theme.named("sky"))
    }

    @Test func readsTheFileTheWebWrites() throws {
        let (store, folder) = store()
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        let json = """
            {"id":"custom-1","name":"Dusk","updated":5,"light":{"background":"#ffeedd","text":"#112233"},\
            "dark":{"background":"#000000","text":"#FFFFFF"}}
            """
        try json.write(to: folder.appending(path: "custom-1.json"), atomically: true, encoding: .utf8)
        try json.write(to: folder.appending(path: "other.json"), atomically: true, encoding: .utf8)
        try "nonsense".write(to: folder.appending(path: "custom-2.json"), atomically: true, encoding: .utf8)
        try json.replacingOccurrences(of: "custom-1", with: "custom-3").replacingOccurrences(
            of: "#ffeedd", with: "#+ffeed"
        )
        .write(to: folder.appending(path: "custom-3.json"), atomically: true, encoding: .utf8)
        store.reload()
        #expect(store.custom.map(\.name) == ["Dusk"], "only a complete file named after its id")
        #expect(store.custom[0].light == Variant(background: 0xFFEEDD, text: 0x112233))
        #expect(store.custom[0].dark == Variant(background: 0x000000, text: 0xFFFFFF))
    }

    @Test func reloadingShowsWhatSyncWroteAndDeleted() throws {
        let (store, folder) = store()
        let other = ThemeStore(directory: folder)
        let saved = other.save(Theme(id: "custom-a", name: "Dusk", light: .black, dark: .black))
        store.reload()
        #expect(store.custom == [saved])
        other.remove(saved.id)
        store.reload()
        #expect(store.custom.isEmpty)
    }
}

extension Variant {
    fileprivate static let black = Variant(background: 0, text: 0xFFFFFF)
}

@MainActor @Suite struct ColorHexTests {
    @Test func aColourFromThePickerComesBackAsItsHex() {
        for hex: UInt32 in [0x000000, 0xFFFFFF, 0x123456, 0xFFEEDD, 0x808080] {
            #expect(Color(hex: hex).hex(in: EnvironmentValues()) == hex)
        }
    }
}
