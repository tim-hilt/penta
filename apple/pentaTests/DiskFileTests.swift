import Foundation
import Testing

@testable import penta

/// Open… and Import…: a Drawing tied to a Disk File (a temporary folder's
/// file) is kept in step with it, through the Gallery and the open Drawing.
@MainActor @Suite struct DiskFileTests {
    private let root: URL
    private let outside: URL
    private let store: DrawingStore
    private let gallery: DrawingsWindow

    init() throws {
        root = FileManager.default.temporaryDirectory
            .appending(path: "DiskFileTests-\(UUID().uuidString)", directoryHint: .isDirectory)
        outside = root.appending(path: "project", directoryHint: .isDirectory)
        let documents = root.appending(path: "Documents", directoryHint: .isDirectory)
        try FileManager.default.createDirectory(at: outside, withIntermediateDirectories: true)
        try FileManager.default.createDirectory(at: documents, withIntermediateDirectories: true)
        store = DrawingStore(
            directory: documents, cacheDirectory: root.appending(path: "Caches"),
            diskFiles: DiskFileTies(directory: root.appending(path: "DiskFiles"), painter: { _ in Self.picture }))
        gallery = DrawingsWindow(over: DrawingsModel(store: store))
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

    /// What the fake painter draws for every Drawing.
    private static let picture = RenderedImage(width: 2, height: 2, bgra: [UInt8](repeating: 255, count: 16))

    /// An Image File in the "project" folder holding `count` rectangles.
    private func imageFile(_ fileName: String = "arch.excalidraw.png", rectangles count: Int = 1) throws -> URL {
        let editor = Editor()
        drawRectangles(count, in: editor)
        let url = outside.appending(path: fileName)
        try ImageFiles.make(picture: Self.picture, drawing: editor.save()).write(to: url)
        return url
    }

    private func elementCount(_ bytes: Data) throws -> Int {
        let editor = Editor()
        try editor.load(bytes: bytes)
        return Int(editor.elementCount())
    }

    private func elementCount(of url: URL) throws -> Int { try elementCount(Data(contentsOf: url)) }

    // MARK: Opened by the system

    @Test func aFileOutsideIsOpenedTied() throws {
        gallery.openFile(at: try diskFile("arch"))

        let id = try #require(gallery.model.drawings.first?.itemID)
        #expect(gallery.open?.name == "arch")
        #expect(store.diskFiles.isTied(id))
    }

    @Test func aFileInTheDrawingsFolderJustOpensThatDrawing() throws {
        let name = try store.add(Editor().save(), named: "mine")

        gallery.openFile(at: store.directory.appending(path: "\(name).excalidraw"))

        #expect(gallery.open?.name == "mine")
        #expect(gallery.model.drawings.count == 1)
        #expect(gallery.failure == nil)
    }

    @Test func aFileInTheCloudFolderIsImportedWithANotice() throws {
        let cloud = outside.appending(path: "penta/Drawings", directoryHint: .isDirectory)
        try FileManager.default.createDirectory(at: cloud, withIntermediateDirectories: true)
        let url = cloud.appending(path: "shared.excalidraw")
        try Editor().save().write(to: url)

        gallery.openFile(at: url, cloudFolder: cloud)

        let id = try #require(gallery.model.drawings.first?.itemID)
        #expect(gallery.open == nil)
        #expect(!store.diskFiles.isTied(id))
        #expect(gallery.notice != nil)
    }

    @Test func aFileThatIsADrawingsDiskFileOpensThatDrawing() throws {
        let url = try diskFile("arch")
        gallery.openFile(at: url)
        gallery.close()

        gallery.openFile(at: url)

        #expect(gallery.open?.name == "arch")
        #expect(gallery.model.drawings.count == 1)
    }

    // MARK: Image Files

    @Test func anImageFileOpensAsADrawingNamedWithoutTheSuffixAndIsTied() throws {
        gallery.addFile(at: try imageFile("arch.excalidraw.png", rectangles: 2), tied: true)

        let id = try #require(gallery.model.drawings.first?.itemID)
        #expect(gallery.failure == nil)
        #expect(gallery.open?.name == "arch")
        #expect(gallery.open?.editor.elementCount() == 2)
        #expect(store.diskFiles.isTied(id))
    }

    @Test func aPlainPNGWithADrawingIsImportedWithoutItsSuffix() throws {
        gallery.addFile(at: try imageFile("scene.png"), tied: false)

        #expect(gallery.model.drawings.map(\.name) == ["scene"])
    }

    @Test func aTakenNameGetsTheNextFreeOneForAnImageFile() throws {
        _ = try store.add(Editor().save(), named: "arch")

        gallery.addFile(at: try imageFile(), tied: false)

        #expect(Set(gallery.model.drawings.map(\.name)) == ["arch", "arch 2"])
    }

    @Test func aPNGWithNoDrawingIsRefused() throws {
        let url = outside.appending(path: "photo.png")
        try Self.picture.pngData().write(to: url)

        gallery.addFile(at: url, tied: true)

        #expect(gallery.failure == String(localized: "“photo.png” has no Drawing in it"))
        #expect(gallery.model.drawings.isEmpty)
    }

    @Test func anImageFileThatIsADrawingsDiskFileOpensThatDrawing() throws {
        let url = try imageFile()
        gallery.addFile(at: url, tied: true)
        gallery.close()

        gallery.openFile(at: url)

        #expect(gallery.open?.name == "arch")
        #expect(gallery.model.drawings.map(\.name) == ["arch"])
    }

    /// Writes `count` rectangles more into the Drawing `name`, as the Image File's new content.
    private func editOutside(_ url: URL, drawing name: String) throws {
        let editor = Editor()
        try editor.load(bytes: store.open(name))
        drawRectangles(1, in: editor)
        try ImageFiles.make(picture: Self.picture, drawing: editor.save()).write(to: url)
    }

    @Test func outsideEditsToAnImageFileAreMergedWhenTheAppComesToTheFront() throws {
        let url = try imageFile()
        gallery.addFile(at: url, tied: true)
        let drawing = try #require(gallery.open)
        try editOutside(url, drawing: "arch")

        drawing.appBecameActive()

        #expect(drawing.editor.elementCount() == 2)
    }

    @Test func outsideEditsToAnImageFileAreMergedOnOpen() throws {
        let url = try imageFile()
        gallery.addFile(at: url, tied: true)
        gallery.close()
        try editOutside(url, drawing: "arch")

        gallery.openFile(at: url)

        #expect(gallery.open?.editor.elementCount() == 2)
    }

    @Test func anImageFileIsNeverOverwrittenWithJSON() throws {
        let url = try imageFile()
        gallery.addFile(at: url, tied: true)
        let drawing = try #require(gallery.open)
        drawRectangles(1, in: drawing.editor)

        drawing.saveNow()

        #expect(ImageFiles.readDrawing(try Data(contentsOf: url)) != nil)
        #expect(try Data(contentsOf: url).starts(with: [0x89, 0x50, 0x4E, 0x47]))
    }

    // MARK: Image Files as Disk Files

    private func isImageFile(_ url: URL, holding count: Int) throws -> Bool {
        let bytes = try Data(contentsOf: url)
        guard bytes.starts(with: [0x89, 0x50, 0x4E, 0x47]), let drawing = ImageFiles.readDrawing(bytes) else {
            return false
        }
        return try elementCount(drawing) == count
    }

    /// The file rewritten as the same Drawing with another picture.
    private func repaint(_ url: URL) throws -> Data {
        let drawing = try #require(ImageFiles.readDrawing(Data(contentsOf: url)))
        let other = ImageFiles.make(
            picture: RenderedImage(width: 3, height: 3, bgra: [UInt8](repeating: 200, count: 36)), drawing: drawing)
        try other.write(to: url)
        return other
    }

    @Test func aSceneChangeWritesANewImageFileToAPNGDiskFile() throws {
        let url = try imageFile()
        gallery.addFile(at: url, tied: true)
        let drawing = try #require(gallery.open)
        drawRectangles(1, in: drawing.editor)
        drawing.editorDidChange()

        drawing.saveNow()

        #expect(try isImageFile(url, holding: 2))
    }

    @Test func noSceneChangeWritesNothingToAPNGDiskFile() throws {
        let url = try imageFile()
        gallery.addFile(at: url, tied: true)
        let drawing = try #require(gallery.open)
        let other = try repaint(url)

        drawing.saveNow()
        drawing.appBecameActive()

        #expect(try Data(contentsOf: url) == other)
    }

    @Test func aMergeOfOutsideEditsIsWrittenBackWithANewPicture() throws {
        let url = try imageFile()
        gallery.addFile(at: url, tied: true)
        let drawing = try #require(gallery.open)
        try editOutside(url, drawing: "arch")
        drawRectangles(1, in: drawing.editor)
        drawing.editorDidChange()

        drawing.appBecameActive()

        #expect(drawing.editor.elementCount() == 3)
        #expect(try isImageFile(url, holding: 3))
    }

    @Test func aDiskFileWhosePictureDiffersButWhoseDrawingIsTheSameIsNotRewritten() throws {
        let url = try imageFile()
        gallery.addFile(at: url, tied: true)
        gallery.close()
        let other = try repaint(url)

        gallery.openFile(at: url)
        gallery.open?.saveNow()

        #expect(try Data(contentsOf: url) == other)
    }

    @Test func anExcalidrawDiskFileStaysJSON() throws {
        let url = try diskFile()
        gallery.addFile(at: url, tied: true)
        let drawing = try #require(gallery.open)
        drawRectangles(1, in: drawing.editor)
        drawing.editorDidChange()

        drawing.saveNow()

        #expect(try elementCount(of: url) == 2)
        #expect(!FileManager.default.fileExists(atPath: url.appendingPathExtension("png").path))
    }

    // MARK: Open and Import

    @Test func openMakesADrawingNamedAfterTheFileAndOpensIt() throws {
        let url = try diskFile("arch", rectangles: 2)

        gallery.addFile(at: url, tied: true)

        #expect(gallery.failure == nil)
        #expect(gallery.open?.name == "arch")
        #expect(gallery.open?.editor.elementCount() == 2)
        #expect(gallery.model.drawings.map(\.name) == ["arch"])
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
        #expect(gallery.model.drawings.isEmpty)
        #expect(try Data(contentsOf: url) == Data("hello".utf8), "never overwritten")
    }

    @Test func importMakesACopyThatIsNotTied() throws {
        let url = try diskFile()

        gallery.addFile(at: url, tied: false)
        let drawing = try #require(gallery.model.drawings.first)
        let id = try #require(drawing.itemID)

        #expect(gallery.open == nil)
        #expect(!store.diskFiles.isTied(id))
        #expect(try elementCount(of: url) == 1)
    }

    @Test func openGivesTheFileItsItemID() throws {
        let url = try diskFile()

        gallery.addFile(at: url, tied: true)

        let id = try #require(gallery.model.drawings.first?.itemID)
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
        gallery.openDrawing(itemID: try #require(gallery.model.drawings.first?.id))

        #expect(try Data(contentsOf: url) == written)
        #expect(try url.resourceValues(forKeys: [.contentModificationDateKey]).contentModificationDate == before)
    }

    // MARK: Outside edits

    @Test func editsOutsideAppearWhenTheDrawingIsOpened() throws {
        let url = try diskFile(rectangles: 1)
        gallery.addFile(at: url, tied: true)
        gallery.close()
        let id = try #require(gallery.model.drawings.first?.id)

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

    // MARK: Save As

    /// A Drawing with a rectangle, open in the Gallery, named "sketch".
    private func openSketch() throws -> OpenDrawing {
        let editor = Editor()
        drawRectangles(1, in: editor)
        let name = try store.add(editor.save(), named: "sketch")
        gallery.model.reload()
        gallery.openDrawing(itemID: try #require(gallery.model.drawings.first { $0.name == name }?.id))
        return try #require(gallery.open)
    }

    private func target(_ name: String) -> URL { outside.appending(path: "\(name).excalidraw") }

    @Test func saveAsWritesTheFileNamesTheDrawingAfterItAndTiesIt() throws {
        let drawing = try openSketch()
        let url = target("arch")

        gallery.saveAs(to: url)

        #expect(gallery.failure == nil)
        #expect(try elementCount(of: url) == 1)
        #expect(drawing.name == "arch")
        #expect(gallery.model.drawings.map(\.name) == ["arch"])
        drawRectangles(1, in: drawing.editor)
        drawing.editorDidChange()
        drawing.saveNow()
        #expect(try elementCount(of: url) == 2, "autosaves write the new Disk File")
    }

    /// SwiftUI closes a file picker before it reports the picked file.
    @Test func aFilePickedForSaveAsAfterThePickerClosedIsSavedTo() throws {
        _ = try openSketch()
        let url = target("arch")

        gallery.picking = .saveAs
        gallery.picking = nil
        gallery.picked(url)

        #expect(gallery.open?.diskFileName == "arch.excalidraw")
    }

    @Test func aFilePickedForOpenAfterThePickerClosedIsOpenedTied() throws {
        let url = try diskFile("arch")

        gallery.picking = .open
        gallery.picking = nil
        gallery.picked(url)

        #expect(gallery.open?.diskFileName == "arch.excalidraw")
    }

    @Test func aFilePickedForImportOrSaveACopyIsNotTied() throws {
        let url = try diskFile("arch")
        gallery.picking = .importCopy
        gallery.picking = nil
        gallery.picked(url)
        #expect(gallery.model.drawings.map(\.name) == ["arch"])
        #expect(gallery.open == nil)

        _ = try openSketch()
        gallery.picking = .saveACopy
        gallery.picking = nil
        gallery.picked(target("copy"))
        #expect(gallery.open?.diskFileName == nil)
    }

    @Test func saveAsToAnImageFileNameWritesTheWholeDrawingAsOne() throws {
        let drawing = try openSketch()
        let url = outside.appending(path: "arch.excalidraw.png")

        gallery.saveAs(to: url)

        #expect(gallery.failure == nil)
        #expect(try isImageFile(url, holding: 1))
        #expect(drawing.name == "arch")
        drawRectangles(1, in: drawing.editor)
        drawing.editorDidChange()
        drawing.saveNow()
        #expect(try isImageFile(url, holding: 2), "the Image File is the Disk File from now on")
    }

    @Test func saveACopyIsTheWholeDrawingAsAnImageFile() async throws {
        let drawing = try openSketch()

        let file = try #require(await gallery.imageFile(named: drawing.name))

        #expect(try elementCount(#require(ImageFiles.readDrawing(file))) == 1)
        #expect(DrawingCopy(name: "sketch", window: gallery).fileName == "sketch.excalidraw.png")
    }

    @Test func aCardSharesTheImageFileOfADrawingThatIsNotOpen() async throws {
        let name = try openSketch().name
        gallery.close()
        #expect(gallery.open == nil)

        let file = try #require(await gallery.imageFile(named: name))

        #expect(try elementCount(#require(ImageFiles.readDrawing(file))) == 1)
        let picture = try #require(RenderedImage(pngData: file))
        #expect(picture.width > 64, "the picture of the Drawing, not the blank one")
        #expect(gallery.open == nil, "shared without opening")
    }

    @Test func anEmptyDrawingIsWrittenAsASmallBlankPicture() throws {
        let empty = DrawingStore(
            directory: store.directory, cacheDirectory: root.appending(path: "Caches"),
            diskFiles: DiskFileTies(directory: root.appending(path: "DiskFiles"), painter: { _ in nil }))
        let bytes = try Editor().save()

        let file = empty.diskFiles.contents(of: bytes, for: outside.appending(path: "empty.excalidraw.png"))

        let picture = try #require(RenderedImage(pngData: file))
        #expect(picture.width > 0 && picture.width <= 64)
        #expect(ImageFiles.readDrawing(file) != nil)
    }

    @Test func saveAsTakesTheNextFreeNameIfTaken() throws {
        _ = try store.add(Editor().save(), named: "arch")
        let drawing = try openSketch()

        gallery.saveAs(to: target("arch"))

        #expect(drawing.name == "arch 2")
    }

    @Test func renamingLaterLeavesTheDiskFileAlone() throws {
        let drawing = try openSketch()
        gallery.saveAs(to: target("arch"))
        gallery.close()

        gallery.renameDrawing(named: "arch", to: "design")
        gallery.openDrawing(itemID: try #require(gallery.model.drawings.first?.id))
        let reopened = try #require(gallery.open)
        drawRectangles(1, in: reopened.editor)
        reopened.saveNow()

        #expect(drawing.name == "arch")
        #expect(FileManager.default.fileExists(atPath: target("arch").path))
        #expect(!FileManager.default.fileExists(atPath: target("design").path))
        #expect(try elementCount(of: target("arch")) == 2)
    }

    @Test func saveAsOfATiedDrawingMovesTheTieAndLeavesTheOldFile() throws {
        let old = try diskFile("old")
        gallery.addFile(at: old, tied: true)
        let drawing = try #require(gallery.open)

        gallery.saveAs(to: target("new"))
        drawRectangles(1, in: drawing.editor)
        drawing.saveNow()

        #expect(try elementCount(of: old) == 1, "the old file stays as it was")
        #expect(try elementCount(of: target("new")) == 2)
    }

    @Test func openingAFileThatIsADrawingsDiskFileOpensThatDrawing() throws {
        let url = try diskFile()
        gallery.addFile(at: url, tied: true)
        gallery.close()

        gallery.addFile(at: url, tied: true)

        #expect(gallery.open?.name == "arch")
        #expect(gallery.model.drawings.map(\.name) == ["arch"])
    }

    @Test func saveAsOntoAnotherDrawingsDiskFileReplacesItAndEndsThatTie() throws {
        let url = try diskFile("arch", rectangles: 3)
        gallery.addFile(at: url, tied: true)
        let otherID = try #require(gallery.model.drawings.first?.id)
        gallery.close()
        let drawing = try openSketch()

        gallery.saveAs(to: url)
        drawRectangles(1, in: drawing.editor)
        drawing.saveNow()

        #expect(!store.diskFiles.isTied(otherID))
        #expect(try elementCount(of: url) == 2, "replaced by this Drawing, which now writes it")
        #expect(try elementCount(store.open("arch")) == 3, "the other Drawing is kept")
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
        let id = try #require(gallery.model.drawings.first?.id)
        gallery.close()

        gallery.deleteDrawing(named: "arch")

        #expect(FileManager.default.fileExists(atPath: url.path))
        #expect(!store.diskFiles.isTied(id))
    }

    @Test func aDiskFileGoneEndsTheTieAndKeepsTheDrawing() throws {
        let url = try diskFile()
        gallery.addFile(at: url, tied: true)
        let drawing = try #require(gallery.open)
        let id = try #require(gallery.model.drawings.first?.id)
        try FileManager.default.removeItem(at: url)

        drawing.appBecameActive()

        #expect(!store.diskFiles.isTied(id))
        #expect(try elementCount(store.open("arch")) == 1)
    }

    // MARK: Showing, ending and losing the tie

    @Test func onlyDrawingsWithADiskFileAreMarkedTied() throws {
        gallery.addFile(at: try diskFile("arch"), tied: true)
        gallery.close()
        gallery.addFile(at: try diskFile("copy"), tied: false)

        let tied = gallery.model.drawings.filter(gallery.model.hasDiskFile).map(\.name)

        #expect(tied == ["arch"])
    }

    @Test func theOpenDrawingKnowsItsDiskFilesName() throws {
        gallery.addFile(at: try diskFile("arch"), tied: true)

        #expect(gallery.open?.diskFileName == "arch.excalidraw")
        gallery.close()
        gallery.createDrawing()
        #expect(gallery.open?.diskFileName == nil)
    }

    @Test func stopSavingKeepsTheDrawingAndTheFileAndStopsWriting() throws {
        let url = try diskFile()
        gallery.addFile(at: url, tied: true)
        let drawing = try #require(gallery.open)

        drawing.stopSavingToFile()
        drawRectangles(1, in: drawing.editor)
        drawing.saveNow()

        #expect(drawing.diskFileName == nil)
        #expect(drawing.notice == nil)
        #expect(try elementCount(of: url) == 1, "the file is as it was")
        #expect(try elementCount(store.open("arch")) == 2, "the Drawing is kept and saved")
        gallery.close()
        #expect(!gallery.model.drawings.contains(where: gallery.model.hasDiskFile))
    }

    @Test func aDiskFileGoneTellsTheUser() throws {
        let url = try diskFile()
        gallery.addFile(at: url, tied: true)
        let drawing = try #require(gallery.open)
        try FileManager.default.removeItem(at: url)

        drawing.appBecameActive()

        #expect(drawing.notice?.contains("arch.excalidraw") == true)
        #expect(drawing.diskFileName == nil)
        drawing.dismissNotice()
        #expect(drawing.notice == nil)
    }

    @Test func aDiskFileGoneWhileAwayTellsTheUserOnOpening() throws {
        let url = try diskFile()
        gallery.addFile(at: url, tied: true)
        gallery.close()
        try FileManager.default.removeItem(at: url)

        gallery.openDrawing(itemID: try #require(gallery.model.drawings.first?.id))

        #expect(gallery.open?.notice?.contains("arch.excalidraw") == true)
        #expect(gallery.open?.diskFileName == nil)
    }

    @Test func aBookmarkThatNoLongerResolvesEndsTheTie() throws {
        gallery.addFile(at: try diskFile(), tied: true)
        let drawing = try #require(gallery.open)
        let id = try #require(gallery.model.drawings.first?.id)
        let bookmark = store.diskFiles.directory.appending(path: "\(id)/bookmark")
        try Data("garbage".utf8).write(to: bookmark)

        drawing.appBecameActive()

        #expect(!store.diskFiles.isTied(id))
        #expect(drawing.notice != nil)
    }

    @Test func aDrawingDeletedOutsideTheAppDropsItsTie() throws {
        let url = try diskFile()
        gallery.addFile(at: url, tied: true)
        let id = try #require(gallery.model.drawings.first?.id)
        gallery.close()

        try FileManager.default.removeItem(at: store.directory.appending(path: "arch.excalidraw"))
        gallery.model.syncDidChange(["arch"])

        #expect(!store.diskFiles.isTied(id))
        #expect(FileManager.default.fileExists(atPath: url.path))
    }
}
