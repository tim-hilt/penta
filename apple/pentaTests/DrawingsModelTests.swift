import Foundation
import Testing

@testable import penta

/// The Drawings every Window shares: the list, Sync status and the watching of the folder, on a
/// temporary folder.
@MainActor @Suite struct DrawingsModelTests {
    private let store = DrawingStore.appDrawings(temporary: true)

    @Test func startsWithTheStoredDrawings() throws {
        try store.save(Editor().save(), as: "one")

        #expect(DrawingsModel(store: store).drawings.map(\.name) == ["one"])
    }

    @Test func startingRemovesTheCachesOfDrawingsDeletedFromOutside() throws {
        let orphan = store.cacheDirectory(for: "deleted in Finder")
        try FileManager.default.createDirectory(at: orphan, withIntermediateDirectories: true)

        _ = DrawingsModel(store: store)

        #expect(!FileManager.default.fileExists(atPath: orphan.path))
    }

    @Test func itTellsHowManyItemsAreSyncing() {
        let model = DrawingsModel(store: store)
        #expect(model.syncText == nil)

        model.syncProgress = SyncProgress(done: 3, total: 40)

        #expect(model.syncText == "Syncing 3 of 40 Items")
    }

    @Test func theWarningShowsWhileAccessIsLostOrTheCloudIsFull() {
        let model = DrawingsModel(store: store)
        var shown: [Bool] = []
        for status: SyncStatus? in [nil, .upToDate, .syncing, .offline, .accessLost, .full] {
            model.syncStatus = status
            shown.append(model.showsSyncWarning)
        }

        #expect(shown == [false, false, false, false, true, true])
    }

    // MARK: Files added, renamed and removed outside the app

    private func folder(_ name: String) -> URL { store.directory.appending(path: "\(name).excalidraw") }

    @Test func aFileAddedFromOutsideAppearsWithoutRestarting() async throws {
        let model = DrawingsModel(store: store)
        model.startWatching()
        model.startWatching()  // every Window asks; one watching serves them all

        try Editor().save().write(to: folder("from Files"))

        #expect(await eventually { model.drawings.map(\.name) == ["from Files"] })
    }

    @Test func aFileRemovedFromOutsideDisappears() async throws {
        try store.save(Editor().save(), as: "a")
        try store.save(Editor().save(), as: "b")
        let model = DrawingsModel(store: store)
        model.startWatching()

        try FileManager.default.removeItem(at: folder("a"))

        #expect(await eventually { model.drawings.map(\.name) == ["b"] })
    }

    @Test func aFileRenamedFromOutsideIsListedUnderItsNewName() async throws {
        try store.save(Editor().save(), as: "old")
        let model = DrawingsModel(store: store)
        model.startWatching()

        try FileManager.default.moveItem(at: folder("old"), to: folder("new"))

        #expect(await eventually { model.drawings.map(\.name) == ["new"] })
    }

    @Test func aMalformedFileFromOutsideIsListedAndNeverOverwritten() async throws {
        let junk = Data("not json".utf8)
        let model = DrawingsModel(store: store)
        let window = DrawingsWindow(over: model)
        model.startWatching()

        try junk.write(to: folder("broken"))
        #expect(await eventually { model.drawings.map(\.name) == ["broken"] })

        window.openDrawing(itemID: "broken")
        window.close()
        #expect(window.failure != nil)
        window.duplicateDrawing(named: "broken")
        window.createDrawing()
        window.close()
        #expect(try store.open("broken") == junk)
    }
}
