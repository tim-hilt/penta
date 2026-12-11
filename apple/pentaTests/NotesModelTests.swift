import Foundation
import Testing

@testable import penta

@MainActor @Suite struct NotesModelTests {
    let root = FileManager.default.temporaryDirectory
        .appending(path: UUID().uuidString, directoryHint: .isDirectory)

    func openModel(defaults: UserDefaults? = nil) throws -> NotesModel {
        NotesModel(store: try NoteStore.open(root: root.appending(path: "Notes").path), defaults: defaults)
    }

    func isolatedDefaults() -> UserDefaults {
        UserDefaults(suiteName: "NotesModelTests-\(UUID().uuidString)")!
    }

    @Test func aNewNoteIsOpenWithItsTitleToFocusAndLeavingItEmptyDiscardsIt() throws {
        let model = try openModel()
        model.add()
        let id = try #require(model.openID)
        #expect(model.newID == id)
        #expect(model.notes.map(\.id) == [id])
        model.openID = nil
        #expect(model.notes.isEmpty)
        #expect(model.newID == nil)
    }

    @Test func editsAreSavedAsTypedAndListed() throws {
        let model = try openModel()
        model.add()
        let id = try #require(model.openID)
        model.save(id: id, title: "A *title*", body: "- first line\n")
        model.openID = nil
        #expect(model.notes.map(\.title) == ["A *title*"])
        #expect(model.notes.map(\.preview) == ["first line"])
        #expect(model.note(id: id)?.body == "- first line\n")
    }

    @Test func theListNarrowsToAnExactTagAndANewNoteStartsWithIt() throws {
        let model = try openModel()
        model.add()
        let first = try #require(model.openID)
        model.save(id: first, title: "One", body: "")
        model.setTags(["work"], of: first)
        model.add()
        let second = try #require(model.openID)
        model.save(id: second, title: "Two", body: "")
        model.setTags(["work/meetings"], of: second)
        model.openID = nil
        #expect(model.tagsInUse == ["work", "work/meetings"])
        model.tagFilter = "work"
        #expect(model.notes.map(\.id) == [first])
        model.add()
        let created = try #require(model.openID)
        #expect(model.note(id: created)?.tags == ["work"])
        model.tagFilter = nil
        model.add()
        #expect(model.note(id: try #require(model.openID))?.tags == [])
    }

    @Test func narrowingTellsAViewThatShowedTheListAlready() throws {
        let model = try openModel()
        model.add()
        let id = try #require(model.openID)
        model.setTags(["work"], of: id)
        model.openID = nil
        _ = model.notes
        let invalidated = Flag()
        withObservationTracking {
            _ = model.notes
        } onChange: {
            invalidated.isSet = true
        }
        model.tagFilter = "work"
        #expect(invalidated.isSet)
    }

    @Test func typingTellsAViewOfTheListOnceItPauses() async throws {
        let model = try openModel()
        model.add()
        let id = try #require(model.openID)
        _ = model.notes
        let invalidated = Flag()
        withObservationTracking {
            _ = model.notes
        } onChange: {
            invalidated.isSet = true
        }
        model.save(id: id, title: "T", body: "")
        model.save(id: id, title: "Ti", body: "")
        #expect(!invalidated.isSet)
        #expect(model.notes.map(\.title) == ["Ti"])  // asked for, it is as saved
        #expect(await eventually { invalidated.isSet })
    }

    /// Set from the observation's change handler, which may run on any thread.
    private final class Flag: @unchecked Sendable {
        var isSet = false
    }

    @Test func theNarrowingDropsBackToAllNotesOnceNoNoteCarriesItsTag() throws {
        let model = try openModel()
        model.add()
        let id = try #require(model.openID)
        model.setTags(["work"], of: id)
        model.tagFilter = "work"
        model.setTags([], of: id)
        #expect(model.tagFilter == nil)
        #expect(model.notes.map(\.id) == [id])
    }

    @Test func aDeletedTagIsGoneFromNotes() throws {
        let model = try openModel()
        model.add()
        let id = try #require(model.openID)
        model.setTags(["work", "home"], of: id)
        model.removeTagEverywhere("work")
        #expect(model.note(id: id)?.tags == ["home"])
        #expect(model.notes.first?.tags == ["home"] && model.tagsInUse == ["home"])
    }

    @Test func aNotesTagsAreSetInOrderListedAndKnownToTheApp() throws {
        let model = try openModel()
        model.add()
        let id = try #require(model.openID)
        model.setTags(["work", "home"], of: id)
        #expect(model.note(id: id)?.tags == ["work", "home"])
        model.setTags(["home", "play"], of: id)
        #expect(model.note(id: id)?.tags == ["home", "play"])
        #expect(model.notes.first?.tags == ["home", "play"])
        model.setTags([], of: id)
        #expect(model.notes.first?.tags == [])
        // A Note with Tags but nothing written is still discarded.
        model.openID = nil
        #expect(model.notes.isEmpty)
    }

    @Test func aNoteIsDeletedAndOnlyAskedAboutWithABody() throws {
        let model = try openModel()
        model.add()
        let stub = try #require(model.openID)
        model.save(id: stub, title: "Stub", body: "")
        #expect(!model.confirmsDelete(id: stub))
        model.add()
        let written = try #require(model.openID)
        model.save(id: written, title: "", body: "text")
        #expect(model.confirmsDelete(id: written))
        model.delete(id: written)
        #expect(model.openID == nil)
        #expect(model.notes.map(\.id) == [stub])
    }

    @Test func syncDeletingTheOpenNoteClosesItAndEveryNoteIsListedFlat() throws {
        let model = try openModel()
        model.add()
        let id = try #require(model.openID)
        model.save(id: id, title: "Gone", body: "text")
        let syncs = model.syncs
        // What a Sync step does for a Note Deleted elsewhere.
        try FileManager.default.removeItem(at: root.appending(path: "Notes/\(id).md"))
        model.syncDidChange()
        #expect(model.openID == nil)
        #expect(model.notes.isEmpty)
        #expect(model.syncs == syncs + 1)
    }

    @Test func aNoteInASubdirectoryIsNotListed() throws {
        let model = try openModel()
        model.add()
        let id = try #require(model.openID)
        let notes = root.appending(path: "Notes")
        let work = notes.appending(path: "Work")
        try FileManager.default.createDirectory(at: work, withIntermediateDirectories: true)
        try FileManager.default.copyItem(at: notes.appending(path: "\(id).md"), to: work.appending(path: "\(id).md"))
        model.save(id: id, title: "Kept", body: "x")
        #expect(model.notes.map(\.id) == [id])
        #expect(FileManager.default.fileExists(atPath: work.appending(path: "\(id).md").path))
    }

    @Test func pushingANoteOpensItAndPoppingClosesIt() throws {
        let model = try openModel()
        model.add()
        let id = try #require(model.openID)
        model.save(id: id, title: "Pushed", body: "x")
        model.pushedPath = []
        #expect(model.openID == nil)
        model.pushedPath = [id]
        #expect(model.openID == id)
        #expect(model.pushedPath == [id])
    }

    @Test func theLastNoteOpensAgainUnlessItIsGone() throws {
        let defaults = isolatedDefaults()
        let first = try openModel(defaults: defaults)
        first.add()
        let id = try #require(first.openID)
        first.save(id: id, title: "Back", body: "")
        let again = try openModel(defaults: defaults)
        #expect(again.openID == id)
        #expect(again.pushedPath == [id])
        again.delete(id: id)
        let gone = try openModel(defaults: defaults)
        #expect(gone.openID == nil)
        #expect(gone.pushedPath.isEmpty)
    }

    // MARK: Images

    private var png: Data { TestImages.png(width: 2, height: 2, color: { _, _ in TestImages.blue }) }

    private func fileExists(_ reference: String) -> Bool {
        FileManager.default.fileExists(atPath: root.appending(path: "Notes/\(reference)").path)
    }

    @Test func aPictureIsKeptBesideItsNoteAndReadBack() throws {
        let model = try openModel()
        model.add()
        let id = try #require(model.openID)
        let reference = try #require(model.addAttachment(png, to: id))
        #expect(fileExists(reference))
        #expect(model.attachment(reference, of: id) == png)
        #expect(model.addAttachment(Data("text".utf8), to: id) == nil)
        #expect(model.attachment("missing.png", of: id) == nil)
    }

    private func fixture(_ name: String) -> URL {
        URL(fileURLWithPath: #filePath).deletingLastPathComponent()
            .appending(path: "../../crates/base/tests/fixtures/\(name)").standardized
    }

    @Test func aVideoFileIsCopiedBesideItsNoteAndAnythingElseRefused() throws {
        let model = try openModel()
        model.add()
        let id = try #require(model.openID)
        let mp4 = try #require(model.addAttachment(file: fixture("small.mp4"), to: id))
        let mov = try #require(model.addAttachment(file: fixture("small.mov"), to: id))
        #expect(mp4.hasSuffix(".mp4") && mov.hasSuffix(".mov"))
        #expect(model.attachment(mp4, of: id) == (try Data(contentsOf: fixture("small.mp4"))))
        #expect(
            model.attachments(for: id).file(mov).map {
                FileManager.default.contentsEqual(atPath: $0.path, andPath: fixture("small.mov").path)
            } == true)
        #expect(model.attachments(for: id).file("aaaaaaaaaaaa.mp4") == nil)
        #expect(model.addAttachment(file: fixture("not-a-video.txt"), to: id) == nil)
        model.openID = nil
        #expect(!fileExists(mp4) && !fileExists(mov))
    }

    @Test func anImageRemovedFromTheBodyIsDeletedOnLeavingTheNote() throws {
        let model = try openModel()
        model.add()
        let id = try #require(model.openID)
        let kept = try #require(model.addAttachment(png, to: id))
        let removed = try #require(model.addAttachment(png, to: id))
        model.save(id: id, title: "", body: "![](\(kept))\n\n![](\(removed))")
        model.save(id: id, title: "", body: "![](\(kept))")
        #expect(fileExists(removed), "released on leaving, not before")
        model.openID = nil
        #expect(fileExists(kept))
        #expect(!fileExists(removed))
    }

    @Test func anImageRemovedInEarlierVisitIsReleasedOnTheNextLeave() throws {
        let model = try openModel()
        model.add()
        let id = try #require(model.openID)
        let image = try #require(model.addAttachment(png, to: id))
        model.save(id: id, title: "", body: "![](\(image))")
        model.openID = nil
        model.openID = id
        model.save(id: id, title: "", body: "text")
        model.openID = nil
        #expect(!fileExists(image))
    }

    @Test func deletingANoteDeletesItsImages() throws {
        let model = try openModel()
        model.add()
        let id = try #require(model.openID)
        let image = try #require(model.addAttachment(png, to: id))
        model.save(id: id, title: "", body: "![](\(image))")
        model.delete(id: id)
        #expect(!fileExists(image))
    }

}
