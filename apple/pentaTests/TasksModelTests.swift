import Foundation
import SwiftUI
import Testing

@testable import penta

/// A temporary Tasks folder, which the tests of the model and of a Window open a model over.
@MainActor protocol TasksFolder { var root: URL { get } }

extension TasksFolder {
    /// A model on a Device that has the Filters All Tasks (shown), Active and Backlog, with a Window over it.
    func openModel() throws -> (model: TasksModel, window: TasksWindow) {
        let model = TasksModel(store: try TaskStore.withFilters(root: root.appending(path: "Tasks").path))
        let window = TasksWindow(over: model)
        window.list = .filter(model.filters[0].id)
        return (model, window)
    }

    var june3: Due { Due(date: Day(year: 2025, month: 6, day: 3), time: nil) }

    /// Whether the Attachment `reference` is a file beside the Tasks.
    func fileExists(_ reference: String) -> Bool {
        FileManager.default.fileExists(atPath: root.appending(path: "Tasks/\(reference)").path)
    }

    var png: Data { TestImages.png(width: 2, height: 2, color: { _, _ in TestImages.blue }) }

    func fixture(_ name: String) -> URL {
        URL(fileURLWithPath: #filePath).deletingLastPathComponent()
            .appending(path: "../../crates/base/tests/fixtures/\(name)").standardized
    }

    /// A model on a Device that has no Filters, with a Window over it.
    func openModelWithoutFilters() throws -> (model: TasksModel, window: TasksWindow) {
        let model = TasksModel(store: try TaskStore.open(root: root.appending(path: "Tasks").path))
        return (model, TasksWindow(over: model))
    }
}

@MainActor @Suite struct TasksModelTests: TasksFolder {
    let root = FileManager.default.temporaryDirectory
        .appending(path: UUID().uuidString, directoryHint: .isDirectory)

    // MARK: Changes from outside

    /// A model following its folder, a Window over it showing All Tasks, and a second store on that
    /// folder: the CLI.
    func openModelWithOutsider() throws -> (
        model: TasksModel, window: TasksWindow, outsider: TaskStore, stop: () -> Void
    ) {
        let folder = root.appending(path: "Tasks", directoryHint: .isDirectory)
        let model = TasksModel(store: try TaskStore.withFilters(root: folder.path), folder: folder)
        let window = TasksWindow(over: model)
        window.list = .filter(model.filters[0].id)
        let following = Task { await model.followChangesFromOutside() }
        return (model, window, try TaskStore.open(root: folder.path), { following.cancel() })
    }

    @Test func aTaskCreatedOutsideAppears() async throws {
        let (_, window, outsider, stop) = try openModelWithOutsider()
        defer { stop() }

        _ = try outsider.create(title: "From the CLI", priority: 4, tags: [])

        #expect(await eventually { window.tasks.map(\.title) == ["From the CLI"] })
    }

    @Test func aTaskChangedOutsideUpdatesItsRow() async throws {
        let (model, window, outsider, stop) = try openModelWithOutsider()
        defer { stop() }
        #expect(model.add(title: "Old"))

        let id = window.tasks[0].id
        _ = try outsider.edit(id: id, title: "New", description: "", priority: 4, tags: [], due: nil)

        #expect(await eventually { window.tasks.map(\.title) == ["New"] })
    }

    @Test func aTaskDeletedOutsideLeavesTheList() async throws {
        let (model, window, _, stop) = try openModelWithOutsider()
        defer { stop() }
        #expect(model.add(title: "Gone"))

        try FileManager.default.removeItem(
            at: root.appending(path: "Tasks/\(window.tasks[0].id).md"))

        #expect(await eventually { window.tasks.isEmpty })
    }

    @Test func theAppsOwnWritesLeaveTheListAsItIs() async throws {
        let (model, window, _, stop) = try openModelWithOutsider()
        defer { stop() }
        #expect(model.add(title: "Mine"))
        let before = window.tasks.map(\.id)

        try await Task.sleep(for: .milliseconds(300))

        #expect(window.tasks.map(\.id) == before)
    }

    @Test func aTaskIsAddedWithTheTitleAndPriorityOfQuickAdd() throws {
        let (model, window) = try openModel()
        let quickAdd = TaskQuickAdd()
        quickAdd.replace(start: 0, end: 0, with: "Fix login p1 ")
        #expect(model.add(title: quickAdd.title(), priority: quickAdd.priority() ?? 4, tags: quickAdd.tags()))
        #expect(window.tasks.map(\.title) == ["Fix login"])
        #expect(window.tasks.map(\.priority) == [1])
    }

    @Test func aPriorityPickedAfterAShortcutWinsAndAShortcutTypedAfterThePickWins() throws {
        let (model, window) = try openModel()
        let quickAdd = TaskQuickAdd()
        quickAdd.replace(start: 0, end: 0, with: "Fix p1")
        quickAdd.ignorePriority()  // the Priority menu was used
        #expect(model.add(quickAdd, description: "", priority: 3, tags: []))
        quickAdd.replace(start: 0, end: 6, with: "Call p2")
        #expect(model.add(quickAdd, description: "", priority: 3, tags: []))
        #expect(window.tasks.map(\.priority).sorted() == [2, 3])
    }

    @Test func aNewTaskGetsThePickedTagsAndTheShortcutTags() throws {
        let (model, window) = try openModel()
        let quickAdd = TaskQuickAdd()
        quickAdd.replace(start: 0, end: 0, with: "Fix @bug @home")
        #expect(model.add(quickAdd, description: "", priority: 4, tags: ["home", "ui"]))
        #expect(Set(window.tasks[0].tags.map(\.name)) == ["home", "ui", "bug"])
    }

    @Test func aDueDateIsSavedByTheSheetAndClearedWithNil() throws {
        let (model, window) = try openModel()
        #expect(model.add(title: "Pay rent", due: june3))
        let task = window.tasks[0]
        #expect(task.due == june3)

        let timed = Due(date: june3.date, time: TimeOfDay(hour: 14, minute: 0, offsetMinutes: 120))
        #expect(window.edit(task, title: "Pay rent", description: "", priority: 4, tags: [], due: timed))
        #expect(window.tasks[0].due == timed)

        // Priority and Tag changes from the row keep it.
        model.setPriority(window.tasks[0], to: 1)
        model.toggleTag(window.tasks[0], "home")
        #expect(window.tasks[0].due == timed)

        #expect(window.edit(window.tasks[0], title: "Pay rent", description: "", priority: 1, tags: ["home"], due: nil))
        #expect(window.tasks[0].due == nil)
    }

    @Test func aSubtaskIsAddedWithADueDateAndAnImpossibleOneIsRefused() throws {
        let (model, window) = try openModel()
        model.add(title: "Parent")
        #expect(model.addSubtask(title: "Child", due: june3, under: window.tasks[0]))
        #expect(window.tasks.first { $0.title == "Child" }?.due == june3)
        let impossible = Due(date: Day(year: 2025, month: 2, day: 30), time: nil)
        #expect(!model.addSubtask(title: "Bad", due: impossible, under: window.tasks[0]))
        #expect(!model.add(title: "Bad", due: impossible))
    }

    @Test func aDueShortcutSetsTheDueDateOfANewTaskAndLeavesTheTitle() throws {
        let (model, window) = try openModel()
        let quickAdd = TaskQuickAdd()
        quickAdd.replace(start: 0, end: 0, with: "Call mom tom 14:00 ")
        #expect(model.add(quickAdd, description: "", priority: 4, tags: []))
        let task = window.tasks[0]
        #expect(task.title == "Call mom")
        let tomorrow = Calendar.current.date(byAdding: .day, value: 1, to: .now)!
        #expect(task.due?.date == Due(moment: tomorrow, withTime: false).date)
        #expect(task.due?.time?.hour == 14 && task.due?.time?.minute == 0)
    }

    @Test func aPictureIsKeptAsAnImageAndReadBack() throws {
        let model = try openModel().model
        let reference = try #require(model.addAttachment(png))
        #expect(reference.hasSuffix(".png"))
        #expect(model.attachment(reference) == png)
        #expect(fileExists(reference))
        #expect(model.addAttachment(Data("text".utf8)) == nil)
        #expect(model.attachment("missing.png") == nil)
    }

    @Test func aTaskIsAddedWithTheTagsOfQuickAddCreatingNewOnes() throws {
        let (model, window) = try openModel()
        let quickAdd = TaskQuickAdd()
        quickAdd.replace(start: 0, end: 0, with: "Fix login @bug @ui/nav @bug")
        #expect(model.add(title: quickAdd.title(), priority: quickAdd.priority() ?? 4, tags: quickAdd.tags()))
        #expect(window.tasks.map(\.title) == ["Fix login"])
        #expect(window.tasks[0].tags.map(\.name) == ["bug", "ui/nav"])
        #expect(model.allTags.map(\.name) == ["bug", "ui/nav"])
    }

    @Test func aSubtaskIsAddedWithThePriorityOfQuickAdd() throws {
        let (model, window) = try openModel()
        #expect(model.add(title: "Parent"))
        let quickAdd = TaskQuickAdd()
        quickAdd.replace(start: 0, end: 0, with: "p2 Child")
        #expect(
            model.addSubtask(
                title: quickAdd.title(), priority: quickAdd.priority() ?? 4, tags: quickAdd.tags(),
                under: window.tasks[0]
            ))
        #expect(window.tasks.map(\.title) == ["Parent", "Child"])
        #expect(window.tasks.map(\.priority) == [4, 2])
    }

    @Test func aTitleOfOnlyShortcutsIsRefusedLikeAnEmptyOne() throws {
        let (model, window) = try openModel()
        let quickAdd = TaskQuickAdd()
        quickAdd.replace(start: 0, end: 0, with: "p1")
        #expect(!model.add(title: quickAdd.title(), priority: quickAdd.priority() ?? 4))
        #expect(window.tasks.isEmpty)
    }

    @Test func everyTagIsListedAlphabeticallyEvenOneNoTaskCarriesAnyMore() throws {
        let (model, window) = try openModel()
        #expect(model.allTags.isEmpty)
        #expect(model.add(title: "Buy milk"))
        let task = window.tasks[0]
        window.edit(task, title: "Buy milk", description: "", priority: 4, tags: ["work/x", "home"], due: nil)
        window.edit(task, title: "Buy milk", description: "", priority: 4, tags: ["work/x"], due: nil)
        #expect(model.allTags.map(\.name) == ["home", "work/x"])
    }

    @Test func tagsAreListedByRelevanceAndAResetPutsOneLast() throws {
        let (model, window) = try openModel()
        #expect(model.add(title: "One"))
        #expect(model.add(title: "Two"))
        window.edit(window.tasks[0], title: "One", description: "", priority: 4, tags: ["home", "work"], due: nil)
        window.edit(window.tasks[1], title: "Two", description: "", priority: 4, tags: ["work"], due: nil)
        #expect(model.allTags.map(\.name) == ["work", "home"])
        #expect(model.allTags.map(\.relevance) == [2, 1])
        model.resetTagRelevance("work")
        #expect(model.allTags.map(\.name) == ["home", "work"])
        #expect(model.suggestTags("", leaveOut: []).matches == ["home", "work"])
    }

    @Test func aTagColorShowsInTheOpenListAtOnceAndDefaultResetsIt() throws {
        let (model, window) = try openModel()
        #expect(model.add(title: "Buy milk"))
        window.edit(window.tasks[0], title: "Buy milk", description: "", priority: 4, tags: ["home", "work"], due: nil)
        #expect(window.tasks[0].tags.map(\.color) == [nil, nil])
        model.setTagColor("work", to: "#d0021b")
        #expect(window.tasks[0].tags.map(\.color) == [nil, "#d0021b"])
        #expect(model.allTags.map(\.color) == [nil, "#d0021b"])
        #expect(try openModel().model.allTags.map(\.color) == [nil, "#d0021b"])
        model.setTagColor("work", to: nil)
        #expect(window.tasks[0].tags.map(\.color) == [nil, nil])
    }

    @Test func deletingATagRemovesItFromEveryTaskAndForgetsItsColor() throws {
        let (model, window) = try openModel()
        #expect(model.add(title: "Buy milk"))
        window.edit(window.tasks[0], title: "Buy milk", description: "", priority: 4, tags: ["home", "work"], due: nil)
        model.setTagColor("work", to: "#d0021b")
        model.deleteTag("work")
        #expect(window.tasks[0].tags.map(\.name) == ["home"])
        #expect(model.allTags.map(\.name) == ["home"])
        window.edit(window.tasks[0], title: "Buy milk", description: "", priority: 4, tags: ["home", "work"], due: nil)
        #expect(model.allTags.map(\.color) == [nil, nil])
        #expect(try openModel().model.allTags.map(\.name) == ["home", "work"])
    }

    /// Notes and Bookmarks on the same Tags file as `openModel`'s Tasks.
    func openOtherContexts() throws -> (notes: NotesModel, bookmarks: BookmarksModel) {
        (
            NotesModel(store: try NoteStore.open(root: root.appending(path: "Notes").path)),
            BookmarksModel(store: try BookmarkStore.open(root: root.appending(path: "Bookmarks").path))
        )
    }

    @Test func renamingATagReachesNotesAndBookmarksInPlaceOfTheOldName() throws {
        let (model, window) = try openModel()
        let (notes, bookmarks) = try openOtherContexts()
        #expect(model.add(title: "Buy milk"))
        window.edit(window.tasks[0], title: "Buy milk", description: "", priority: 4, tags: ["wrok"], due: nil)
        let notesWindow = NotesWindow(over: notes)
        notesWindow.add()
        let note = try #require(notesWindow.openID)
        notes.setTags(["home", "wrok"], of: note)
        let details = Details(title: "T", site: "", cover: nil, excerpt: "", author: "", published: "")
        let saved = try bookmarks.store.save(
            address: "https://example.com/a", details: details, title: "", tags: ["wrok", "home"], article: nil,
            images: [:])
        notesWindow.tagFilter = "wrok"
        let bookmarksWindow = BookmarksWindow(over: bookmarks)
        bookmarksWindow.tagFilter = "wrok"

        #expect(model.renameTag("wrok", to: "work", notes: notes, bookmarks: bookmarks))

        #expect(window.tasks[0].tags.map(\.name) == ["work"])
        #expect(notes.note(id: note)?.tags == ["home", "work"] && notesWindow.tagFilter == "work")
        #expect(bookmarks.bookmarks.first { $0.id == saved.bookmark.id }?.tags == ["work", "home"])
        #expect(bookmarksWindow.tagFilter == "work" && bookmarksWindow.shown.count == 1)
    }

    @Test func renamingATagMovesItOnEveryTaskAndKeepsItsColorAndRelevance() throws {
        let (model, window) = try openModel()
        let (notes, bookmarks) = try openOtherContexts()
        #expect(model.add(title: "Buy milk"))
        window.edit(window.tasks[0], title: "Buy milk", description: "", priority: 4, tags: ["home", "wrok"], due: nil)
        model.setTagColor("wrok", to: "#d0021b")
        #expect(model.renameTag("wrok", to: "work", notes: notes, bookmarks: bookmarks))
        #expect(window.tasks[0].tags.map(\.name) == ["home", "work"])
        #expect(model.allTags.map(\.name) == ["home", "work"])
        #expect(model.allTags.map(\.color) == [nil, "#d0021b"])
        #expect(model.allTags.map(\.relevance) == [1, 1])
        #expect(try openModel().model.allTags.map(\.name) == ["home", "work"])
    }

    @Test func renamingATagOntoAnExistingOneMergesKeepingItsColorAndSummingRelevance() throws {
        let (model, window) = try openModel()
        let (notes, bookmarks) = try openOtherContexts()
        #expect(model.add(title: "Buy milk"))
        window.edit(window.tasks[0], title: "Buy milk", description: "", priority: 4, tags: ["wrok", "work"], due: nil)
        model.setTagColor("wrok", to: "#d0021b")
        model.setTagColor("work", to: "#00ff00")
        #expect(model.mergesTag("work") && !model.mergesTag("job"))
        #expect(model.canRenameTag("wrok", to: "work"))

        #expect(model.renameTag("wrok", to: "work", notes: notes, bookmarks: bookmarks))

        #expect(window.tasks[0].tags.map(\.name) == ["work"])
        #expect(model.allTags.map(\.name) == ["work"])
        #expect(model.allTags.map(\.color) == ["#00ff00"])
        #expect(model.allTags.map(\.relevance) == [2])
    }

    @Test func renamingATagToAnInvalidOrUnchangedNameChangesNothing() throws {
        let (model, window) = try openModel()
        let (notes, bookmarks) = try openOtherContexts()
        #expect(model.add(title: "Buy milk"))
        window.edit(window.tasks[0], title: "Buy milk", description: "", priority: 4, tags: ["home", "work"], due: nil)
        for new in ["", "Bad Name", "work"] {
            #expect(!model.canRenameTag("work", to: new))
            #expect(!model.renameTag("work", to: new, notes: notes, bookmarks: bookmarks))
        }
        #expect(model.canRenameTag("work", to: "job"))
        #expect(!model.renameTag("unknown", to: "other", notes: notes, bookmarks: bookmarks))
        #expect(window.tasks[0].tags.map(\.name) == ["home", "work"])
    }

    @Test func cancellingTheDeleteConfirmationChangesNothing() throws {
        let (model, window) = try openModel()
        #expect(model.add(title: "Buy milk"))
        window.edit(window.tasks[0], title: "Buy milk", description: "", priority: 4, tags: ["work"], due: nil)
        var delete = TagDeletion()
        delete.ask(for: "work")
        #expect(delete.pending == "work")
        delete.cancel()
        #expect(delete.pending == nil)
        #expect(model.allTags.map(\.name) == ["work"])
        #expect(window.tasks[0].tags.map(\.name) == ["work"])
    }

    @Test func aTagColorRoundTripsThroughAColor() {
        #expect(Color(tagColor: "#d0021b")?.tagColor == "#d0021b")
        #expect(Color(tagColor: "red") == nil)
    }

    @Test func aNewTaskAppearsInTheListItWasAddedTo() throws {
        let (model, window) = try openModel()
        #expect(model.add(title: "Buy milk"))
        #expect(window.tasks.map(\.title) == ["Buy milk"])
    }

    @Test func aTaskThatSyncWroteAppearsOnceTheListIsToldSoAndOneItDeletedLeaves() throws {
        let (model, window) = try openModel()
        let file = root.appending(path: "Tasks/aaaaaaaaaaaa.md")
        try
            "---\nid: aaaaaaaaaaaa\ntitle: From afar\npriority: 4\nstate: active\norder: 1\nupdated: 2024-01-01T00:00:00Z\n---\n"
            .write(to: file, atomically: true, encoding: .utf8)
        #expect(window.tasks.isEmpty)
        model.syncDidChange()
        #expect(window.tasks.map(\.title) == ["From afar"])
        try FileManager.default.removeItem(at: file)
        model.syncDidChange()
        #expect(window.tasks.isEmpty)
    }

    @Test func aClosedTaskLeavesAtOnceAndIsDeletedOnCommit() throws {
        let (model, window) = try openModel()
        model.add(title: "Buy milk")
        model.close(window.tasks[0], as: .done)
        #expect(window.tasks.isEmpty && model.pendingCloses == [.done])
        #expect(try openModel().window.tasks.map(\.title) == ["Buy milk"])  // nothing saved yet
        model.commit()
        #expect(window.tasks.isEmpty && model.pendingCloses.isEmpty)
        #expect(try openModel().window.tasks.isEmpty)
    }

    @Test func closesPileUpAndRevertBringsThemAllBack() throws {
        let (model, window) = try openModel()
        for title in ["a", "b", "c"] { model.add(title: title) }
        model.close(window.tasks[0], as: .done)
        model.close(window.tasks[0], as: .rejected)
        #expect(window.tasks.map(\.title) == ["c"] && model.pendingCloses == [.done, .rejected])
        model.revert()
        #expect(window.tasks.map(\.title) == ["a", "b", "c"] && model.pendingCloses.isEmpty)
        model.commit()
        #expect(try openModel().window.tasks.count == 3)
    }

    @Test func keepsTheDescriptionsMarkdownAsTyped() throws {
        let (model, window) = try openModel()
        let text = "## Shops\n- *a* [b](https://c.d)\n1. x\n1. y\n```\n`z`\n```"
        #expect(model.add(title: "Buy milk", description: text))
        #expect(window.tasks.map(\.description) == [text])
        #expect(window.edit(window.tasks[0], title: "Buy milk", description: text, priority: 4, tags: [], due: nil))
        #expect(window.tasks.map(\.description) == [text])
    }

    @Test func addsATaskWithADescription() throws {
        let (model, window) = try openModel()
        #expect(model.add(title: "Buy milk", description: "Two litres"))
        #expect(window.tasks.map(\.description) == ["Two litres"])
        #expect(model.addSubtask(title: "Oat", description: "Barista", under: window.tasks[0]))
        #expect(window.tasks.map(\.description) == ["Two litres", "Barista"])
    }

    @Test func anEmptyTitleAddsNothing() throws {
        let (model, window) = try openModel()
        #expect(!model.add(title: "  \n"))
        #expect(window.tasks.isEmpty)
    }

    @Test func tasksStayAcrossLaunches() throws {
        try openModel().model.add(title: "Kept")
        #expect(try openModel().window.tasks.map(\.title) == ["Kept"])
    }

    @Test func subtasksAreTheDirectOpenOnesInListOrder() throws {
        let (model, window) = try openModel()
        model.add(title: "p")
        let p = window.tasks[0]
        model.addSubtask(title: "rejected", under: p)
        model.addSubtask(title: "deep", under: window.subtasks(of: p.id)[0])
        model.addSubtask(title: "kept", under: p)
        model.close(window.subtasks(of: p.id)[0], as: .rejected)
        model.commit()
        #expect(window.subtasks(of: p.id).map(\.title) == ["kept"])
        #expect(window.subtasks(of: p.id).first?.parentTitle == "p")
        #expect(window.subtasks(of: "unknown").isEmpty)
    }

    @Test func aSubtaskIsDoneRevertedAndRejectedInItsParentsSection() throws {
        let (model, window) = try openModel()
        model.add(title: "p")
        let p = window.tasks[0]
        for title in ["a", "b"] { model.addSubtask(title: title, under: p) }
        model.addSubtask(title: "deep", under: window.subtasks(of: p.id)[0])

        model.close(window.subtasks(of: p.id)[0], as: .done)
        #expect(window.subtasks(of: p.id).map(\.title) == ["b"])
        #expect(window.task(id: p.id)?.openSubtasks == 1)

        model.revert()
        #expect(window.subtasks(of: p.id).map(\.title) == ["a", "b"])
        #expect(window.task(id: p.id)?.openSubtasks == 2)

        model.close(window.subtasks(of: p.id)[0], as: .rejected)
        #expect(window.subtasks(of: p.id).map(\.title) == ["b"])
        #expect(window.task(id: p.id)?.openSubtasks == 1)
        #expect(window.tasks.map(\.title) == ["p", "b"])  // "a" and its Subtask "deep" went together
    }

    @Test func aBlockerIsSavedToo() throws {
        let (model, window) = try openModel()
        model.add(title: "far")
        model.add(title: "a")
        let far = window.tasks[0]
        model.setBlockedBy(window.tasks[1], to: [far.id])
        window.edit(far, title: "far2", description: "", priority: 4, tags: [], due: nil)
        #expect(window.task(id: far.id)?.title == "far2")
    }

    @Test func editingChangesTheRowAndStaysAcrossLaunches() throws {
        let (model, window) = try openModel()
        model.add(title: "Buy milk")
        #expect(
            window.edit(
                window.tasks[0], title: "Buy oat milk", description: "Two litres", priority: 1, tags: [], due: nil))
        #expect(window.tasks.map(\.title) == ["Buy oat milk"])
        #expect(window.tasks.map(\.description) == ["Two litres"])
        #expect(window.tasks.map(\.priority) == [1])
        #expect(try openModel().window.tasks.map(\.priority) == [1])
    }

    @Test func editingToAnEmptyTitleKeepsTheOldTitleAndSavesTheRest() throws {
        let (model, window) = try openModel()
        model.add(title: "Keep")
        #expect(window.edit(window.tasks[0], title: " ", description: "x", priority: 1, tags: [], due: nil))
        #expect(window.tasks.map(\.title) == ["Keep"])
        #expect(window.tasks.map(\.description) == ["x"])
        #expect(try openModel().window.tasks.map(\.title) == ["Keep"])
    }

    @Test func aTitleWithSurroundingSpacesIsSavedTrimmed() throws {
        let (model, window) = try openModel()
        model.add(title: "t")
        #expect(window.edit(window.tasks[0], title: "  Spaced  ", description: "", priority: 4, tags: [], due: nil))
        #expect(try openModel().window.tasks.map(\.title) == ["Spaced"])
    }

    @Test func anEditKeepsTheLastSavedTitleEvenFromAStaleTask() throws {
        let (model, window) = try openModel()
        model.add(title: "Old")
        let stale = window.tasks[0]
        window.edit(stale, title: "New", description: "", priority: 4, tags: ["a"], due: nil)
        #expect(window.edit(stale, title: "", description: "", priority: 4, tags: [], due: nil))
        #expect(window.tasks.map(\.title) == ["New"])
        #expect(window.tasks[0].tags.isEmpty)
    }

    @Test func tagsAreAddedAndRemovedOnSave() throws {
        let (model, window) = try openModel()
        model.add(title: "t")
        #expect(
            window.edit(window.tasks[0], title: "t", description: "", priority: 4, tags: ["home", "work/x"], due: nil))
        #expect(window.tasks[0].tags.map(\.name) == ["home", "work/x"])
        #expect(window.edit(window.tasks[0], title: "t", description: "", priority: 4, tags: ["work/x"], due: nil))
        #expect(try openModel().window.tasks[0].tags.map(\.name) == ["work/x"])
    }

    @Test func anInvalidTagSavesNothing() throws {
        let (model, window) = try openModel()
        model.add(title: "t")
        #expect(!window.edit(window.tasks[0], title: "new", description: "", priority: 4, tags: ["Bad"], due: nil))
        #expect(window.tasks[0].title == "t")
    }

    @Test func knownTagsAreSuggestedByPrefixThenAnywhere() throws {
        let (model, window) = try openModel()
        model.add(title: "t")
        window.edit(
            window.tasks[0], title: "t", description: "", priority: 4, tags: ["home", "work", "network"], due: nil)
        #expect(model.suggestTags("w", leaveOut: []).matches == ["work", "network"])
        #expect(model.suggestTags("w", leaveOut: ["work"]).matches == ["network"])
        #expect(
            model.suggestTags("", leaveOut: []) == TagSuggestions(matches: ["home", "network", "work"], create: false))
        #expect(model.suggestTags("x", leaveOut: []) == TagSuggestions(matches: [], create: true))
        #expect(!model.suggestTags("work", leaveOut: []).create)
    }

    @Test func forbiddenTagCharactersAreStripped() {
        #expect(TasksModel.allowedTagText("Work 1/x") == "ork1/x")
    }

    @Test func aSubtaskIsListedAfterItsParentWithTheMarkers() throws {
        let (model, window) = try openModel()
        model.add(title: "Parent")
        #expect(model.addSubtask(title: "Child", under: window.tasks[0]))
        #expect(!model.addSubtask(title: " ", under: window.tasks[0]))
        #expect(window.tasks.map(\.title) == ["Parent", "Child"])
        #expect(window.tasks.map(\.parentTitle) == [nil, "Parent"])
        #expect(window.tasks.map(\.openSubtasks) == [1, 0])
    }

    @Test func aTaskThatIsParentAndSubtaskHasBothMarkersAndOnlyOpenSubtasksAreCounted() throws {
        let (model, window) = try openModel()
        model.add(title: "Parent")
        model.addSubtask(title: "Child", under: window.tasks[0])
        model.addSubtask(title: "Grandchild", under: window.tasks[1])
        model.close(window.tasks[2], as: .done)
        model.commit()
        #expect(window.tasks.map(\.title) == ["Parent", "Child"])
        #expect(window.tasks[1].parentTitle == "Parent")
        #expect(window.tasks[1].openSubtasks == 0)
    }

    @Test func closingAParentClosesItsSubtasksAndRevertBringsThemBack() throws {
        let (model, window) = try openModel()
        model.add(title: "Parent")
        model.addSubtask(title: "Child", under: window.tasks[0])
        model.close(window.tasks[0], as: .done)
        #expect(window.tasks.isEmpty)
        model.revert()
        #expect(window.tasks.map(\.title) == ["Parent", "Child"])
    }

    @Test func aClosedSubtaskLeavesTheList() throws {
        let (model, window) = try openModel()
        model.add(title: "Parent")
        model.addSubtask(title: "Child", under: window.tasks[0])
        model.close(window.tasks[1], as: .rejected)
        model.commit()
        #expect(window.tasks.map(\.title) == ["Parent"])
    }

    @Test func aDropZoneIsTheRowsTopQuarterMiddleHalfOrBottomQuarter() {
        #expect(
            [0, 24, 25, 50, 75, 76, 100].map { DropZone(y: $0, height: 100) }
                == [.before, .before, .onto, .onto, .onto, .after, .after])
    }

    @Test func aDropOnARowMovesBeforeOrAfterItOrMakesASubtask() {
        let rows = ["a", "b", "c"]
        #expect(RowDrop(dragging: "c", on: "a", at: .before, rows: rows) == .move(before: "a"))
        #expect(RowDrop(dragging: "c", on: "a", at: .after, rows: rows) == .move(before: "b"))
        #expect(RowDrop(dragging: "a", on: "c", at: .after, rows: rows) == .move(before: nil))
        #expect(RowDrop(dragging: "a", on: "b", at: .onto, rows: rows) == .onto(parent: "b"))
        #expect(RowDrop(dragging: "a", on: nil, at: .onto, rows: rows) == .move(before: nil))
        // Not on the dragged row, nor across Groups.
        #expect(RowDrop(dragging: "a", on: "a", at: .onto, rows: rows) == nil)
        #expect(RowDrop(dragging: "x", on: "a", at: .before, rows: rows) == nil)
        #expect(RowDrop(dragging: "a", on: "x", at: .before, rows: rows) == nil)
    }

    @Test func aSubtaskIsDraggedAmongItsSiblings() throws {
        let (model, window) = try openModel()
        model.add(title: "p")
        model.add(title: "other")
        let p = window.tasks[0]
        for title in ["x", "y", "z"] { model.addSubtask(title: title, under: p) }
        model.moveSubtask(of: p.id, from: [2], to: 0)
        #expect(window.subtasks(of: p.id).map(\.title) == ["z", "x", "y"])
        model.moveSubtask(of: p.id, from: [0], to: 3)
        #expect(window.subtasks(of: p.id).map(\.title) == ["x", "y", "z"])
        #expect(window.subtasks(of: p.id).map(\.parent) == [p.id, p.id, p.id])
        #expect(try openModel().window.subtasks(of: p.id).map(\.title) == ["x", "y", "z"])
    }

    @Test func aTaskIsBlockedWhileATaskItIsBlockedByIsOpen() throws {
        let (model, window) = try openModel()
        for title in ["a", "b"] { model.add(title: title) }
        #expect(model.setBlockedBy(window.tasks[0], to: [window.tasks[1].id]))
        #expect(window.tasks.map(\.blocked) == [true, false])
        #expect(window.tasks[0].blockedBy.map(\.title) == ["b"])
        model.close(window.tasks[1], as: .done)
        model.commit()
        #expect(window.tasks.map(\.blocked) == [false])
    }

    @Test func aBlockedByIsRemovedAndRefusedWhenItClosesALoop() throws {
        let (model, window) = try openModel()
        for title in ["a", "b"] { model.add(title: title) }
        let (a, b) = (window.tasks[0], window.tasks[1])
        #expect(model.setBlockedBy(a, to: [b.id]))
        #expect(!model.setBlockedBy(window.tasks[1], to: [a.id]))
        #expect(model.setBlockedBy(window.tasks[0], to: []))
        #expect(window.tasks.map(\.blocked) == [false, false])
    }

    @Test func candidatesLeaveOutATaskThatWouldCloseALoop() throws {
        let (model, window) = try openModel()
        for title in ["a", "b"] { model.add(title: title) }
        model.setBlockedBy(window.tasks[1], to: [window.tasks[0].id])
        #expect(window.blockerCandidates(for: window.tasks[0]).isEmpty)
    }

    @Test func candidatesLeaveOutTheTaskItsParentItsSubtasksExistingBlockersAndLoops() throws {
        let (model, window) = try openModel()
        for title in ["a", "b"] { model.add(title: title) }
        model.add(title: "later")
        let (a, b) = (window.tasks[0], window.tasks[1])
        model.addSubtask(title: "sub", under: a)
        model.setBlockedBy(a, to: [b.id])
        #expect(window.blockerCandidates(for: a).map(\.title).sorted() == ["later"])
        #expect(window.blockerCandidates(for: b).map(\.title).sorted() == ["later", "sub"])
    }

    // MARK: Filters

    @Test func aQueryOffersKnownTagsAfterAtAndMarksUnknownOnes() throws {
        let model = try openModel().model
        model.add(title: "t", tags: ["work", "network", "home"])
        #expect(model.suggestQueryTags("@a & !@w") == ["work", "network"])
        #expect(model.suggestQueryTags("@work ").isEmpty)
        #expect(TasksModel.completingQuery("@a & !@w", with: "work") == "@a & !@work")
        let check = model.checkQuery("@work | !@nope")
        #expect(check.problem == nil)
        #expect(check.unknown == ["nope"])
        #expect(TasksModel.allowedQueryText("@Work & !@Ho_me") == "@work & !@home")
    }

    @Test func aQueryTakesWildcardsSuggestingNothingForThemAndMarkingThoseThatFitNoTag() throws {
        let (model, window) = try openModelWithoutFilters()
        model.add(title: "t", tags: ["work-backlog"])
        #expect(TasksModel.allowedQueryText("@*Backlog") == "@*backlog")
        #expect(model.suggestQueryTags("@*back").isEmpty)
        #expect(model.checkQuery("@*backlog | @*nope*").unknown == ["*nope*"])
        window.addFilter(title: "Backlogs", query: "@*backlog")
        #expect(model.filters[0].matches == 1)
    }

    @Test func aFilterKeepsNamingATagAfterItIsDeleted() throws {
        let (model, window) = try openModelWithoutFilters()
        model.add(title: "t", tags: ["x"])
        window.addFilter(title: "F", query: "!@x")
        model.deleteTag("x")
        #expect(model.filters[0].query == "!@x")
        #expect(model.checkQuery("!@x").unknown == ["x"])
    }

    @Test func aFilterWithoutTitleOrWithAnUnreadableQueryIsRefused() throws {
        let (model, window) = try openModelWithoutFilters()
        #expect(!window.addFilter(title: "  ", query: "@work"))
        #expect(!window.addFilter(title: "Work", query: "@work &"))
        #expect(model.filters.isEmpty)
        #expect(model.checkQuery("@work &").problem?.position == 7)
        #expect(model.checkQuery("@work").problem == nil)
    }

    @Test func aPriorityIsSetKeepingTheOtherFields() throws {
        let (model, window) = try openModel()
        model.add(title: "t", description: "d", priority: 3, tags: ["work"])
        let task = window.tasks[0]
        model.setPriority(task, to: 1)
        let saved = try #require(window.task(id: task.id))
        #expect((saved.priority, saved.title, saved.description) == (1, "t", "d"))
        #expect(saved.tags.map(\.name) == ["work"])
    }

    @Test func aPriorityIsNotWrittenWhenItIsTheOneSaved() async throws {
        let (model, window) = try openModel()
        model.add(title: "t", priority: 3)
        func stamps() -> [String: Date] {
            let files = FileManager.default.enumerator(
                at: root, includingPropertiesForKeys: [.contentModificationDateKey])
            return Dictionary(
                uniqueKeysWithValues: (files?.allObjects as? [URL] ?? []).compactMap { url in
                    (try? url.resourceValues(forKeys: [.contentModificationDateKey]).contentModificationDate)
                        .map { (url.path, $0) }
                })
        }
        let before = stamps()
        try await Task.sleep(for: .milliseconds(50))
        model.setPriority(window.tasks[0], to: 3)
        #expect(stamps() == before)
    }

    @Test func aTagIsAddedAndRemovedWithoutTouchingTheRest() throws {
        let (model, window) = try openModel()
        model.add(title: "t", description: "d", priority: 2, tags: ["work"])
        let task = window.tasks[0]
        #expect(model.toggleTag(task, "home"))
        var saved = try #require(window.task(id: task.id))
        #expect(Set(saved.tags.map(\.name)) == ["work", "home"])
        #expect((saved.priority, saved.title, saved.description) == (2, "t", "d"))
        #expect(model.toggleTag(task, "work"))  // `task` is stale: it is toggled as saved now
        saved = try #require(window.task(id: task.id))
        #expect(saved.tags.map(\.name) == ["home"])
    }

    @Test func aNewTagBecomesKnownAndAnInvalidOneIsRefused() throws {
        let (model, window) = try openModel()
        model.add(title: "t")
        #expect(!model.toggleTag(window.tasks[0], "No Good"))
        #expect(window.tasks[0].tags.isEmpty)
        #expect(model.toggleTag(window.tasks[0], "fresh"))
        #expect(model.allTags.map(\.name).contains("fresh"))
    }

    @Test func theSortKeysComeFromTheCore() {
        #expect(sortKeys() == [.manual, .priority, .due])
        #expect(sortWithKey(sort: .manual, key: .priority) == .priority(.ascending))
        #expect(sortWithKey(sort: .priority(.descending), key: .priority) == .priority(.descending))
    }

    @Test func aFilterIsEditedKeepingItsPlaceAndRefusingWhatCreatingRefuses() throws {
        let (model, window) = try openModelWithoutFilters()
        window.addFilter(title: "Work", query: "@work")
        window.addFilter(title: "Home", query: "@home")
        let id = model.filters[0].id

        #expect(model.editFilter(id, title: "Office", query: "@office", groupBy: ""))
        #expect(model.filters.map(\.title) == ["Office", "Home"])
        #expect(model.filters[0].query == "@office")
        #expect(!model.editFilter(id, title: " ", query: "@office", groupBy: ""))
        #expect(!model.editFilter(id, title: "Office", query: "@office |", groupBy: ""))
        #expect(model.filters[0].query == "@office")
    }

    @Test func theGroupByFieldSuggestsTagsNotYetListed() throws {
        let model = try openModel().model
        model.add(title: "t", tags: ["work", "wine", "home"])
        #expect(model.suggestGroupByTags("@work @w") == ["wine"])
        #expect(model.suggestGroupByTags("@w") == ["wine", "work"])
        #expect(model.suggestGroupByTags("@work ").isEmpty)
        #expect(TasksModel.completingQuery("@work @w", with: "wine") == "@work @wine")
    }

    @Test func filtersAreReorderedAndCountTheirActiveTasks() throws {
        let (model, window) = try openModelWithoutFilters()
        model.add(title: "one", tags: ["a"])
        model.add(title: "two", tags: ["a"])
        window.addFilter(title: "A", query: "@a")
        window.addFilter(title: "B", query: "@b")
        window.addFilter(title: "C", query: "@c")
        #expect(model.filters.map(\.matches) == [2, 0, 0])

        model.moveFilters(from: IndexSet(integer: 2), to: 0)
        #expect(model.filters.map(\.title) == ["C", "A", "B"])
        model.moveFilters(from: IndexSet(integer: 0), to: 3)
        #expect(model.filters.map(\.title) == ["A", "B", "C"])
    }
}

extension TaskStore {
    /// A store whose Filters are All Tasks, Active and Backlog, the
    /// lists most tests start from; created once, when there are no Filters.
    static func withFilters(root: String) throws -> TaskStore {
        let store = try TaskStore.open(root: root)
        guard try store.filters(now: .current).isEmpty else { return store }
        for (title, query) in [("All Tasks", "*"), ("Active", "!@backlog"), ("Backlog", "@backlog")] {
            try store.createFilter(title: title, query: query, groupBy: "", now: .current)
        }
        return store
    }
}
