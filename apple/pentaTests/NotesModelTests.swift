import Foundation
import Testing

@testable import penta

/// The Notes and their operations; what a Window shows of them is in `NotesWindowTests`.
@MainActor @Suite struct NotesModelTests {
    let root = FileManager.default.temporaryDirectory
        .appending(path: UUID().uuidString, directoryHint: .isDirectory)

    func openModel() throws -> NotesModel {
        NotesModel(store: try NoteStore.open(root: root.appending(path: "Notes").path))
    }

    /// A Note with `title`, as written in a Window and left.
    func addNote(_ model: NotesModel, title: String = "", body: String = "", tags: [String] = []) throws -> String {
        let id = try #require(model.create(tags: tags)).id
        model.save(id: id, title: title, body: body)
        return id
    }

    @Test func theSampleNotesAreInTheSameOrderEveryTime() throws {
        let orders = try (0..<5).map { launch in
            let folder = root.appending(path: "Launch\(launch)", directoryHint: .isDirectory)
            let store = try NoteStore.open(root: folder.path)
            NotesModel.addSamples(to: store, in: folder, many: true)
            return NotesModel(store: store).notes(tagged: nil).map(\.title)
        }
        #expect(orders[0].prefix(3) == ["Reply to Anna", "Reading list", ""])
        #expect(orders[0].count == 34)
        #expect(Set(orders).count == 1)
    }

    @Test func editsAreSavedAsTypedAndListed() throws {
        let model = try openModel()
        let id = try addNote(model, title: "A *title*", body: "- first line\n")
        #expect(model.notes(tagged: nil).map(\.title) == ["A *title*"])
        #expect(model.notes(tagged: nil).map(\.preview) == ["first line"])
        #expect(model.note(id: id)?.body == "- first line\n")
    }

    @Test func theListNarrowsToAnExactTag() throws {
        let model = try openModel()
        let first = try addNote(model, title: "One", tags: ["work"])
        let second = try addNote(model, title: "Two", tags: ["work/meetings"])
        #expect(model.tagsInUse == ["work", "work/meetings"])
        #expect(model.notes(tagged: "work").map(\.id) == [first])
        #expect(Set(model.notes(tagged: nil).map(\.id)) == [first, second])
    }

    @Test func typingTellsAViewOfTheListOnceItPauses() async throws {
        let model = try openModel()
        let id = try #require(model.create(tags: [])).id
        _ = model.notes(tagged: nil)
        let invalidated = Flag()
        withObservationTracking {
            _ = model.notes(tagged: nil)
        } onChange: {
            invalidated.isSet = true
        }
        model.save(id: id, title: "T", body: "")
        model.save(id: id, title: "Ti", body: "")
        #expect(!invalidated.isSet)
        #expect(model.notes(tagged: nil).map(\.title) == ["Ti"])  // asked for, it is as saved
        #expect(await eventually { invalidated.isSet })
    }

    /// Set from the observation's change handler, which may run on any thread.
    private final class Flag: @unchecked Sendable {
        var isSet = false
    }

    @Test func aDeletedTagIsGoneFromNotes() throws {
        let model = try openModel()
        let id = try addNote(model, tags: ["work", "home"])
        model.removeTagEverywhere("work")
        #expect(model.note(id: id)?.tags == ["home"])
        #expect(model.notes(tagged: nil).first?.tags == ["home"] && model.tagsInUse == ["home"])
    }

    @Test func aNotesTagsAreSetInOrderAndListed() throws {
        let model = try openModel()
        let id = try addNote(model, tags: ["work", "home"])
        #expect(model.note(id: id)?.tags == ["work", "home"])
        model.setTags(["home", "play"], of: id)
        #expect(model.note(id: id)?.tags == ["home", "play"])
        #expect(model.notes(tagged: nil).first?.tags == ["home", "play"])
        model.setTags([], of: id)
        #expect(model.notes(tagged: nil).first?.tags == [])
    }

    @Test func leavingANoteDiscardsItOnlyIfEmpty() throws {
        let model = try openModel()
        let empty = try #require(model.create(tags: ["work"])).id  // Tags alone don't count
        let written = try addNote(model, title: "Kept")
        model.leave(id: empty, keeping: [])
        model.leave(id: written, keeping: [])
        #expect(model.notes(tagged: nil).map(\.id) == [written])
    }

    @Test func aNoteIsDeletedAndOnlyAskedAboutWithABody() throws {
        let model = try openModel()
        let stub = try addNote(model, title: "Stub")
        #expect(!model.confirmsDelete(id: stub))
        let written = try addNote(model, body: "text")
        #expect(model.confirmsDelete(id: written))
        model.delete(id: written)
        #expect(model.notes(tagged: nil).map(\.id) == [stub])
    }

    @Test func syncChangingTheFilesIsCountedAndListed() throws {
        let model = try openModel()
        let id = try addNote(model, title: "Gone", body: "text")
        let syncs = model.syncs
        // What a Sync step does for a Note Deleted elsewhere.
        try FileManager.default.removeItem(at: root.appending(path: "Notes/\(id).md"))
        model.syncDidChange()
        #expect(model.notes(tagged: nil).isEmpty)
        #expect(model.syncs == syncs + 1)
    }

    @Test func aNoteInASubdirectoryIsNotListed() throws {
        let model = try openModel()
        let id = try addNote(model)
        let notes = root.appending(path: "Notes")
        let work = notes.appending(path: "Work")
        try FileManager.default.createDirectory(at: work, withIntermediateDirectories: true)
        try FileManager.default.copyItem(at: notes.appending(path: "\(id).md"), to: work.appending(path: "\(id).md"))
        model.save(id: id, title: "Kept", body: "x")
        #expect(model.notes(tagged: nil).map(\.id) == [id])
        #expect(FileManager.default.fileExists(atPath: work.appending(path: "\(id).md").path))
    }

    // MARK: Images

    private var png: Data { TestImages.png(width: 2, height: 2, color: { _, _ in TestImages.blue }) }

    private func fileExists(_ reference: String) -> Bool {
        FileManager.default.fileExists(atPath: root.appending(path: "Notes/\(reference)").path)
    }

    @Test func aPictureIsKeptBesideItsNoteAndReadBack() throws {
        let model = try openModel()
        let id = try addNote(model)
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
        let id = try addNote(model)
        let mp4 = try #require(model.addAttachment(file: fixture("small.mp4"), to: id))
        #expect(mp4.hasSuffix(".mp4"))
        #expect(model.attachment(mp4, of: id) == (try Data(contentsOf: fixture("small.mp4"))))
        #expect(model.addAttachment(file: fixture("not-a-video.txt"), to: id) == nil)
    }

    @Test func deletingANoteDeletesItsImages() throws {
        let model = try openModel()
        let id = try #require(model.create(tags: [])).id
        let image = try #require(model.addAttachment(png, to: id))
        model.save(id: id, title: "", body: "![](\(image))")
        model.delete(id: id)
        #expect(!fileExists(image))
    }
}
