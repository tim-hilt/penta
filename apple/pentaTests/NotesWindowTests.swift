import Foundation
import Testing

@testable import penta

/// What a Window shows of Notes, over the shared `NotesModel`.
@MainActor @Suite struct NotesWindowTests {
    let root = FileManager.default.temporaryDirectory
        .appending(path: UUID().uuidString, directoryHint: .isDirectory)

    func openModel() throws -> NotesModel {
        NotesModel(store: try NoteStore.open(root: root.appending(path: "Notes").path))
    }

    func isolatedDefaults() -> UserDefaults {
        UserDefaults(suiteName: "NotesWindowTests-\(UUID().uuidString)")!
    }

    /// Adds a Note in `window` and types `title` and `body` into it.
    @discardableResult
    func write(_ window: NotesWindow, title: String = "", body: String = "") throws -> String {
        window.add()
        let id = try #require(window.openID)
        window.model.save(id: id, title: title, body: body)
        return id
    }

    @Test func aNewNoteIsOpenWithItsTitleToFocusAndLeavingItEmptyDiscardsIt() throws {
        let window = NotesWindow(over: try openModel())
        window.add()
        let id = try #require(window.openID)
        #expect(window.newID == id)
        #expect(window.notes.map(\.id) == [id])
        window.openID = nil
        #expect(window.notes.isEmpty)
        #expect(window.newID == nil)
    }

    @Test func theListNarrowsToAnExactTagAndANewNoteStartsWithIt() throws {
        let window = NotesWindow(over: try openModel())
        let first = try write(window, title: "One")
        window.model.setTags(["work"], of: first)
        let second = try write(window, title: "Two")
        window.model.setTags(["work/meetings"], of: second)
        window.openID = nil
        #expect(window.model.tagsInUse == ["work", "work/meetings"])
        window.tagFilter = "work"
        #expect(window.notes.map(\.id) == [first])
        window.add()
        let created = try #require(window.openID)
        #expect(window.model.note(id: created)?.tags == ["work"])
        window.tagFilter = nil
        window.add()
        #expect(window.model.note(id: try #require(window.openID))?.tags == [])
    }

    @Test func narrowingTellsAViewThatShowedTheListAlready() throws {
        let window = NotesWindow(over: try openModel())
        window.add()
        let id = try #require(window.openID)
        window.model.setTags(["work"], of: id)
        window.openID = nil
        _ = window.notes
        let invalidated = Flag()
        withObservationTracking {
            _ = window.notes
        } onChange: {
            invalidated.isSet = true
        }
        window.tagFilter = "work"
        #expect(invalidated.isSet)
    }

    /// Set from the observation's change handler, which may run on any thread.
    private final class Flag: @unchecked Sendable {
        var isSet = false
    }

    @Test func theNarrowingDropsBackToAllNotesOnceNoNoteCarriesItsTag() throws {
        let window = NotesWindow(over: try openModel())
        window.add()
        let id = try #require(window.openID)
        window.model.setTags(["work"], of: id)
        window.tagFilter = "work"
        window.model.setTags([], of: id)
        #expect(window.tagFilter == nil)
        #expect(window.notes.map(\.id) == [id])
    }

    @Test func aRenamedTagIsFollowedByTheWindowsNarrowedToIt() throws {
        let model = try openModel()
        let narrowed = NotesWindow(over: model)
        let other = NotesWindow(over: model)
        let id = try write(narrowed, title: "One")
        model.setTags(["wrok"], of: id)
        narrowed.tagFilter = "wrok"
        model.setTags(["work"], of: id)  // what renaming does to the files
        model.tagRenamed(from: "wrok", to: "work")
        #expect(narrowed.tagFilter == "work")
        #expect(other.tagFilter == nil)
    }

    @Test func twoWindowsKeepTheirOwnTagFilterAndOpenNote() throws {
        let model = try openModel()
        let first = NotesWindow(over: model)
        let second = NotesWindow(over: model)
        let work = try write(first, title: "Work")
        model.setTags(["work"], of: work)
        let home = try write(second, title: "Home")
        model.setTags(["home"], of: home)

        first.tagFilter = "work"
        second.tagFilter = "home"
        #expect(first.notes.map(\.id) == [work] && second.notes.map(\.id) == [home])
        #expect(first.openID == work && second.openID == home)

        first.openID = nil
        #expect(second.openID == home)
        #expect(second.tagFilter == "home")
    }

    @Test func aNoteSavedInOneWindowShowsRenamedInTheOthersList() async throws {
        let model = try openModel()
        let first = NotesWindow(over: model)
        let second = NotesWindow(over: model)
        let id = try write(first, title: "Old")
        _ = second.notes
        let invalidated = Flag()
        withObservationTracking {
            _ = second.notes
        } onChange: {
            invalidated.isSet = true
        }
        model.save(id: id, title: "New", body: "")
        #expect(second.notes.map(\.title) == ["New"])
        #expect(await eventually { invalidated.isSet })
    }

    @Test func addingANoteOpensItOnlyInTheWindowItWasAddedFromWithThatWindowsTag() throws {
        let model = try openModel()
        let first = NotesWindow(over: model)
        let second = NotesWindow(over: model)
        let id = try write(first, title: "One")
        model.setTags(["work"], of: id)
        first.tagFilter = "work"
        first.add()
        let added = try #require(first.openID)
        #expect(model.note(id: added)?.tags == ["work"])
        #expect(second.openID == nil && second.newID == nil)
    }

    @Test func typingTellsAViewOfTheListOnceItPauses() async throws {
        let window = NotesWindow(over: try openModel())
        window.add()
        let id = try #require(window.openID)
        _ = window.notes
        let invalidated = Flag()
        withObservationTracking {
            _ = window.notes
        } onChange: {
            invalidated.isSet = true
        }
        window.model.save(id: id, title: "T", body: "")
        window.model.save(id: id, title: "Ti", body: "")
        #expect(!invalidated.isSet)
        #expect(window.notes.map(\.title) == ["Ti"])  // asked for, it is as saved
        #expect(await eventually { invalidated.isSet })
    }

    @Test func deletingTheOpenNoteClosesItInItsWindowOnly() throws {
        let model = try openModel()
        let first = NotesWindow(over: model)
        let second = NotesWindow(over: model)
        let id = try write(first, title: "Stub", body: "text")
        let other = try write(second, title: "Other")
        model.delete(id: id)
        #expect(first.openID == nil)
        #expect(second.openID == other)
        #expect(first.notes.map(\.id) == [other])
    }

    @Test func syncDeletingTheOpenNoteClosesIt() throws {
        let model = try openModel()
        let window = NotesWindow(over: model)
        let id = try write(window, title: "Gone", body: "text")
        try FileManager.default.removeItem(at: root.appending(path: "Notes/\(id).md"))
        model.syncDidChange()
        #expect(window.openID == nil)
        #expect(window.notes.isEmpty)
    }

    @Test func pushingANoteOpensItAndPoppingClosesIt() throws {
        let window = NotesWindow(over: try openModel())
        let id = try write(window, title: "Pushed", body: "x")
        window.pushedPath = []
        #expect(window.openID == nil)
        window.pushedPath = [id]
        #expect(window.openID == id)
        #expect(window.pushedPath == [id])
    }

    @Test func theLastNoteOpensAgainUnlessItIsGone() throws {
        let defaults = isolatedDefaults()
        let model = try openModel()
        let first = NotesWindow(over: model, remembering: defaults)
        let id = try write(first, title: "Back")
        let again = NotesWindow(over: model, remembering: defaults)
        #expect(again.openID == id)
        #expect(again.pushedPath == [id])
        model.delete(id: id)
        let gone = NotesWindow(over: model, remembering: defaults)
        #expect(gone.openID == nil)
        #expect(gone.pushedPath.isEmpty)
    }

    @Test func aMatchToRevealIsTakenOnceByItsNote() throws {
        let window = NotesWindow(over: try openModel())
        window.revealing = ("a", "Café")
        #expect(window.takeRevealing(in: "b") == nil)
        #expect(window.takeRevealing(in: "a") == "Café")
        #expect(window.takeRevealing(in: "a") == nil)
    }

    // MARK: Images

    private var png: Data { TestImages.png(width: 2, height: 2, color: { _, _ in TestImages.blue }) }

    private func fileExists(_ reference: String) -> Bool {
        FileManager.default.fileExists(atPath: root.appending(path: "Notes/\(reference)").path)
    }

    @Test func aVideoFileAddedInTheWindowIsReadBackAndDeletedOnLeavingUnlessShown() throws {
        let window = NotesWindow(over: try openModel())
        window.add()
        let id = try #require(window.openID)
        let source = window.attachments(for: id)
        let mp4 = try #require(source.addFile(fixture("small.mp4")))
        let mov = try #require(source.addFile(fixture("small.mov")))
        #expect(
            source.file(mov).map {
                FileManager.default.contentsEqual(atPath: $0.path, andPath: fixture("small.mov").path)
            } == true)
        #expect(source.file("aaaaaaaaaaaa.mp4") == nil)
        window.openID = nil
        #expect(!fileExists(mp4) && !fileExists(mov))
    }

    private func fixture(_ name: String) -> URL {
        URL(fileURLWithPath: #filePath).deletingLastPathComponent()
            .appending(path: "../../crates/base/tests/fixtures/\(name)").standardized
    }

    @Test func anImageRemovedFromTheBodyIsDeletedOnLeavingTheNote() throws {
        let window = NotesWindow(over: try openModel())
        window.add()
        let id = try #require(window.openID)
        let source = window.attachments(for: id)
        let kept = try #require(source.add(png))
        let removed = try #require(source.add(png))
        window.model.save(id: id, title: "", body: "![](\(kept))\n\n![](\(removed))")
        window.model.save(id: id, title: "", body: "![](\(kept))")
        #expect(fileExists(removed), "released on leaving, not before")
        window.openID = nil
        #expect(fileExists(kept))
        #expect(!fileExists(removed))
    }

    @Test func anImageRemovedInEarlierVisitIsReleasedOnTheNextLeave() throws {
        let window = NotesWindow(over: try openModel())
        window.add()
        let id = try #require(window.openID)
        let image = try #require(window.attachments(for: id).add(png))
        window.model.save(id: id, title: "", body: "![](\(image))")
        window.openID = nil
        window.openID = id
        window.model.save(id: id, title: "", body: "text")
        window.openID = nil
        #expect(!fileExists(image))
    }
}
