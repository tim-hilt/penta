import Foundation
import Testing

@testable import pkm

/// Open… and Import…: a Drawing tied to a Disk File (a temporary folder's
/// file) is kept in step with it, through the Gallery and the open Drawing.
@MainActor @Suite struct DiskFileTests {
    private let root: URL
    private let outside: URL
    private let store: DrawingStore
    private let gallery: Gallery

    init() throws {
        root = FileManager.default.temporaryDirectory
            .appending(path: "DiskFileTests-\(UUID().uuidString)", directoryHint: .isDirectory)
        outside = root.appending(path: "project", directoryHint: .isDirectory)
        let documents = root.appending(path: "Documents", directoryHint: .isDirectory)
        try FileManager.default.createDirectory(at: outside, withIntermediateDirectories: true)
        try FileManager.default.createDirectory(at: documents, withIntermediateDirectories: true)
        store = DrawingStore(directory: documents, cacheDirectory: root.appending(path: "Caches"))
        gallery = Gallery(store: store)
    }

    private func mouse(_ phase: PointerPhase, _ x: Double, _ y: Double) -> PointerEvent {
        PointerEvent(
            id: 0, phase: phase, x: x, y: y, kind: .mouse, button: .primary, pressure: 0.5, timestamp: 0,
            modifiers: Modifiers(shift: false, ctrl: false, alt: false, meta: false))
    }

    private func drawRectangles(_ count: Int, in editor: Editor) {
        for index in 0..<count {
            let y = Double(index) * 100
            editor.setTool(tool: .rectangle)
            editor.pointer(event: mouse(.down, 10, y))
            editor.pointer(event: mouse(.move, 80, y + 50))
            editor.pointer(event: mouse(.up, 80, y + 50))
        }
    }

    /// A Disk File in the "project" folder holding `count` rectangles.
    private func diskFile(_ name: String = "arch", rectangles count: Int = 1) throws -> URL {
        let editor = Editor()
        drawRectangles(count, in: editor)
        let url = outside.appending(path: "\(name).excalidraw")
        try editor.save().write(to: url)
        return url
    }

    private func elementCount(_ bytes: Data) throws -> Int {
        let editor = Editor()
        try editor.load(bytes: bytes)
        return Int(editor.elementCount())
    }

    private func elementCount(of url: URL) throws -> Int { try elementCount(Data(contentsOf: url)) }

    // MARK: Open and Import

    @Test func openMakesADrawingNamedAfterTheFileAndOpensIt() throws {
        let url = try diskFile("arch", rectangles: 2)

        gallery.addFile(at: url, tied: true)

        #expect(gallery.failure == nil)
        #expect(gallery.open?.name == "arch")
        #expect(gallery.open?.editor.elementCount() == 2)
        #expect(gallery.drawings.map(\.name) == ["arch"])
    }

    @Test func aTakenNameGetsTheNextFreeOne() throws {
        _ = try store.add(Editor().save(), named: "arch")

        gallery.addFile(at: try diskFile("arch"), tied: true)

        #expect(gallery.open?.name == "arch 2")
    }

    @Test func aFileThatIsNoDrawingIsNotOpened() throws {
        let url = outside.appending(path: "notes.excalidraw")
        try Data("hello".utf8).write(to: url)

        gallery.addFile(at: url, tied: true)

        #expect(gallery.failure != nil)
        #expect(gallery.open == nil)
        #expect(gallery.drawings.isEmpty)
        #expect(try Data(contentsOf: url) == Data("hello".utf8), "never overwritten")
    }

    @Test func importMakesACopyThatIsNotTied() throws {
        let url = try diskFile()

        gallery.addFile(at: url, tied: false)
        let drawing = try #require(gallery.drawings.first)
        let id = try #require(drawing.itemID)

        #expect(gallery.open == nil)
        #expect(!store.diskFiles.isTied(id))
        #expect(try elementCount(of: url) == 1)
    }

    @Test func openGivesTheFileItsItemID() throws {
        let url = try diskFile()

        gallery.addFile(at: url, tied: true)

        let id = try #require(gallery.drawings.first?.itemID)
        #expect(drawingItemId(bytes: try Data(contentsOf: url)) == id)
        #expect(store.diskFiles.isTied(id))
    }

    // MARK: Autosave writes the Disk File

    @Test func everyAutosaveAlsoWritesTheDiskFile() throws {
        let url = try diskFile(rectangles: 1)
        gallery.addFile(at: url, tied: true)
        let drawing = try #require(gallery.open)

        drawRectangles(2, in: drawing.editor)
        drawing.editorDidChange()
        drawing.saveNow()

        #expect(try elementCount(of: url) == 3)
    }

    @Test func viewingWithoutChangingNeverWritesTheDiskFile() throws {
        let url = try diskFile()
        gallery.addFile(at: url, tied: true)
        let written = try Data(contentsOf: url)
        let before = try #require(
            try url.resourceValues(forKeys: [.contentModificationDateKey]).contentModificationDate)
        Thread.sleep(forTimeInterval: 0.05)

        gallery.open?.saveNow()
        gallery.open?.appBecameActive()
        gallery.close()
        gallery.openDrawing(itemID: try #require(gallery.drawings.first?.id))

        #expect(try Data(contentsOf: url) == written)
        #expect(try url.resourceValues(forKeys: [.contentModificationDateKey]).contentModificationDate == before)
    }

    // MARK: Outside edits

    @Test func editsOutsideAppearWhenTheDrawingIsOpened() throws {
        let url = try diskFile(rectangles: 1)
        gallery.addFile(at: url, tied: true)
        gallery.close()
        let id = try #require(gallery.drawings.first?.id)

        let editor = Editor()
        try editor.load(bytes: Data(contentsOf: url))
        drawRectangles(2, in: editor)
        try editor.save().write(to: url)
        gallery.openDrawing(itemID: id)

        #expect(gallery.open?.editor.elementCount() == 3)
    }

    @Test func editsOutsideAppearOnTheOpenDrawingWhenTheAppBecomesActive() throws {
        let url = try diskFile(rectangles: 1)
        gallery.addFile(at: url, tied: true)
        let drawing = try #require(gallery.open)
        drawRectangles(1, in: drawing.editor)  // an unsaved edit of ours
        drawing.editorDidChange()

        let editor = Editor()
        try editor.load(bytes: Data(contentsOf: url))
        drawRectangles(1, in: editor)
        try editor.save().write(to: url)
        drawing.appBecameActive()

        #expect(drawing.editor.elementCount() == 3, "both sides' edits merged per Element")
        #expect(try elementCount(of: url) == 3)
        #expect(try elementCount(store.open(drawing.name)) == 3)
    }

    // MARK: Device state

    @Test func theTieSurvivesARelaunch() throws {
        let url = try diskFile()
        gallery.addFile(at: url, tied: true)
        let name = try #require(gallery.open?.name)
        gallery.close()

        let relaunched = DrawingStore(
            directory: store.directory, cacheDirectory: store.cacheDirectory, diskFiles: store.diskFiles)
        let drawing = try OpenDrawing(name: name, store: relaunched)
        drawRectangles(2, in: drawing.editor)
        drawing.editorDidChange()
        drawing.saveNow()

        #expect(try elementCount(of: url) == 3)
    }

    @Test func theTieLivesOutsideTheDrawingsFolder() throws {
        gallery.addFile(at: try diskFile(), tied: true)

        let inDrawings = try FileManager.default.contentsOfDirectory(atPath: store.directory.path)
        #expect(inDrawings == ["arch.excalidraw"])
        #expect(!store.diskFiles.directory.path.hasPrefix(store.directory.path))
    }

    @Test func deletingTheDrawingLeavesTheFileAndEndsTheTie() throws {
        let url = try diskFile()
        gallery.addFile(at: url, tied: true)
        let id = try #require(gallery.drawings.first?.id)
        gallery.close()

        gallery.deleteDrawing(named: "arch")

        #expect(FileManager.default.fileExists(atPath: url.path))
        #expect(!store.diskFiles.isTied(id))
    }

    @Test func aDiskFileGoneEndsTheTieAndKeepsTheDrawing() throws {
        let url = try diskFile()
        gallery.addFile(at: url, tied: true)
        let drawing = try #require(gallery.open)
        let id = try #require(gallery.drawings.first?.id)
        try FileManager.default.removeItem(at: url)

        drawing.appBecameActive()

        #expect(!store.diskFiles.isTied(id))
        #expect(try elementCount(store.open("arch")) == 1)
    }
}
