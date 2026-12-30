import Foundation
import Testing

@testable import penta

/// What a Window shows of Drawings: Gallery → Drawing → back, on a temporary folder.
@MainActor @Suite struct DrawingsWindowTests {
    private let store = DrawingStore.appDrawings(temporary: true)

    /// A Window over its own model of the store.
    private func makeWindow() -> DrawingsWindow { DrawingsWindow(over: DrawingsModel(store: store)) }

    @Test func startsWithNothingOpen() throws {
        try store.save(Editor().save(), as: "one")

        let window = makeWindow()

        #expect(window.model.drawings.map(\.name) == ["one"])
        #expect(window.open == nil)
    }

    @Test func creatingADrawingOpensAnEmptyOne() {
        let window = makeWindow()

        window.createDrawing()

        #expect(window.open?.name.hasPrefix("Untitled ") == true)
        #expect(window.open?.editor.elementCount() == 0)
        #expect(window.failure == nil)
    }

    @Test func goingBackSavesTheDrawingAndListsIt() throws {
        let window = makeWindow()
        window.createDrawing()
        let drawing = try #require(window.open)
        draw(in: drawing)

        window.close()

        #expect(window.open == nil)
        #expect(window.model.drawings.map(\.name) == [drawing.name])
        let saved = Editor()
        try saved.load(bytes: store.open(drawing.name))
        #expect(saved.elementCount() == 1)
    }

    /// Draws a rectangle in `drawing`.
    private func draw(in drawing: OpenDrawing) {
        drawing.editor.setTool(tool: .rectangle)
        for (phase, x) in [(PointerPhase.down, 10.0), (.move, 90), (.up, 90)] {
            drawing.editor.pointer(
                event: PointerEvent(
                    id: 0, phase: phase, x: x, y: x, kind: .mouse, button: .primary, pressure: 0.5, timestamp: 0,
                    modifiers: Modifiers(shift: false, ctrl: false, alt: false, meta: false)))
        }
        drawing.editorDidChange()
    }

    /// Whether files can be written into the Drawings folder; a full disk refuses them as this does.
    private func setWritable(_ writable: Bool) throws {
        try FileManager.default.setAttributes(
            [.posixPermissions: writable ? 0o755 : 0o555], ofItemAtPath: store.directory.path)
    }

    private func savedElements(_ name: String) throws -> UInt64 {
        let saved = Editor()
        try saved.load(bytes: store.open(name))
        return saved.elementCount()
    }

    @Test func aDrawingThatCannotBeSavedKeepsItsChangesAndTellsTheUser() throws {
        let window = makeWindow()
        window.createDrawing(named: "full")
        draw(in: try #require(window.open))
        try setWritable(false)
        defer { try? setWritable(true) }

        window.close()
        #expect(window.open == nil)
        #expect(window.failure?.contains("“full”") == true)

        window.openDrawing(itemID: window.model.drawings[0].id)
        #expect(window.open?.editor.elementCount() == 1)
        window.close()

        try setWritable(true)
        window.model.reload()
        #expect(try savedElements("full") == 1)
    }

    @Test func aDrawingThatCouldNotBeSavedStaysDeleted() throws {
        let window = makeWindow()
        window.createDrawing(named: "full")
        draw(in: try #require(window.open))
        try setWritable(false)
        defer { try? setWritable(true) }
        window.close()
        try setWritable(true)

        // By Sync or in Files, before the changes are tried again.
        try FileManager.default.removeItem(at: store.directory.appending(path: "full.excalidraw"))
        window.model.reload()

        #expect(window.model.drawings.isEmpty)
    }

    @Test func openingAnotherDrawingSavesTheOneOpenBefore() throws {
        try store.save(Data(contentsOf: SampleDrawing.url), as: "sample")
        let window = makeWindow()
        window.createDrawing(named: "first")
        draw(in: try #require(window.open))

        window.openDrawing(itemID: try #require(window.model.drawings.first { $0.name == "sample" }?.id))

        #expect(window.open?.name == "sample")
        #expect(try savedElements("first") == 1)
    }

    @Test func goingBackFromAnEmptyDrawingRemovesItFromTheGallery() {
        let window = makeWindow()
        window.createDrawing()

        window.close()

        #expect(window.open == nil)
        #expect(window.model.drawings.isEmpty)
    }

    @Test func openingAListedDrawingShowsIt() throws {
        try store.save(Data(contentsOf: SampleDrawing.url), as: "sample")
        let window = makeWindow()

        window.openDrawing(itemID: window.model.drawings[0].id)

        #expect(window.open?.name == "sample")
        #expect(window.open?.editor.elementCount() == 8)
    }

    @Test func aLinkToAKnownItemOpensItAndToAnUnknownOneLeavesTheGalleryWithoutFailure() throws {
        try store.save(Data(contentsOf: SampleDrawing.url), as: "sample")
        let window = makeWindow()

        window.openDrawing(linkedItemID: "nope")
        #expect(window.open == nil)
        #expect(window.failure == nil)

        window.openDrawing(linkedItemID: window.model.drawings[0].id)
        #expect(window.open?.name == "sample")
    }

    @Test func aDrawingThatCannotBeOpenedStaysInTheGalleryWithAFailure() throws {
        try store.save(Data("not json".utf8), as: "broken")
        let window = makeWindow()

        window.openDrawing(itemID: "broken")

        #expect(window.open == nil)
        #expect(window.failure != nil)
        #expect(try store.open("broken") == Data("not json".utf8))
    }

    // MARK: Rename, duplicate, delete

    @Test func aRenamedDrawingIsListedUnderItsNewName() throws {
        try store.save(Editor().save(), as: "old")
        let window = makeWindow()

        window.renameDrawing(named: "old", to: "new")

        #expect(window.model.drawings.map(\.name) == ["new"])
        #expect(window.failure == nil)
    }

    @Test func renamingToATakenNameTellsTheUserAndChangesNothing() throws {
        try store.save(Data("a".utf8), as: "a")
        try store.save(Data("b".utf8), as: "b")
        let window = makeWindow()

        window.renameDrawing(named: "a", to: "b")

        #expect(window.failure?.contains("“b”") == true)
        #expect(Set(window.model.drawings.map(\.name)) == ["a", "b"])
        #expect(try store.open("b") == Data("b".utf8))
    }

    @Test func renamingToAnEmptyNameTellsTheUser() throws {
        try store.save(Editor().save(), as: "a")
        let window = makeWindow()

        window.renameDrawing(named: "a", to: " ")

        #expect(window.failure != nil)
        #expect(window.model.drawings.map(\.name) == ["a"])
    }

    @Test func aDuplicateIsListedNextToTheOriginal() throws {
        try store.save(Editor().save(), as: "plan")
        let window = makeWindow()

        window.duplicateDrawing(named: "plan")

        #expect(window.model.drawings.count == 2)
        #expect(window.model.drawings.map(\.name).contains("plan"))
        #expect(window.open == nil, "the Gallery stays")
        #expect(window.failure == nil)
    }

    @Test func aDeletedDrawingIsGone() throws {
        try store.save(Editor().save(), as: "a")
        try store.save(Editor().save(), as: "b")
        let window = makeWindow()

        window.deleteDrawing(named: "a")

        #expect(window.model.drawings.map(\.name) == ["b"])
        #expect(throws: (any Error).self) { try store.open("a") }
    }

    @Test func aFailedChangeIsClearedByTheNextSuccessfulOne() throws {
        try store.save(Editor().save(), as: "a")
        let window = makeWindow()
        window.deleteDrawing(named: "missing")
        #expect(window.failure != nil)

        window.duplicateDrawing(named: "a")

        #expect(window.failure == nil)
    }

    // MARK: Two Windows over the same Drawings

    @Test func twoWindowsKeepTheirOwnOpenDrawing() throws {
        try store.save(Editor().save(), as: "a")
        try store.save(Editor().save(), as: "b")
        let model = DrawingsModel(store: store)
        let first = DrawingsWindow(over: model)
        let second = DrawingsWindow(over: model)

        first.openDrawing(itemID: try #require(model.drawings.first { $0.name == "a" }?.id))
        second.openDrawing(itemID: try #require(model.drawings.first { $0.name == "b" }?.id))
        #expect(first.open?.name == "a")
        #expect(second.open?.name == "b")

        first.close()
        #expect(first.open == nil)
        #expect(second.open?.name == "b")
    }

    @Test func aDrawingAddedOrRenamedThroughOneWindowShowsInTheOther() throws {
        try store.save(Editor().save(), as: "plan")
        let model = DrawingsModel(store: store)
        let first = DrawingsWindow(over: model)
        let second = DrawingsWindow(over: model)

        first.duplicateDrawing(named: "plan")
        #expect(second.model.drawings.count == 2)

        first.renameDrawing(named: "plan", to: "floor")
        #expect(Set(second.model.drawings.map(\.name)).contains("floor"))
        #expect(!second.model.drawings.map(\.name).contains("plan"))
    }

    @Test func aDrawingRenamedThroughOneWindowIsFollowedAtOnceWhereItIsOpen() throws {
        try store.save(Data(contentsOf: SampleDrawing.url), as: "plan")
        let model = DrawingsModel(store: store)
        let (first, second) = (DrawingsWindow(over: model), DrawingsWindow(over: model))
        second.openDrawing(itemID: model.drawings[0].id)

        first.renameDrawing(named: "plan", to: "floor")

        #expect(second.open?.name == "floor")
    }

    // MARK: Share

    @Test func sharingAMissingDrawingTellsTheUser() async {
        let window = makeWindow()

        #expect(await window.imageFile(named: "Gone") == nil)
        #expect(window.failure != nil)
    }
}
