import Foundation
import SwiftUI
import Testing

@testable import penta

@MainActor @Suite struct TasksModelTests {
    let root = FileManager.default.temporaryDirectory
        .appending(path: UUID().uuidString, directoryHint: .isDirectory)

    /// A model on a Device that has the Filters All Tasks (shown), Active and Backlog.
    func openModel() throws -> TasksModel {
        let model = TasksModel(store: try TaskStore.withFilters(root: root.appending(path: "Tasks").path))
        model.list = .filter(model.filters[0].id)
        return model
    }

    /// A model on a Device that has no Filters.
    func openModelWithoutFilters() throws -> TasksModel {
        TasksModel(store: try TaskStore.open(root: root.appending(path: "Tasks").path))
    }

    // MARK: Changes from outside

    /// A model shown on All Tasks, following its folder, and a second store on that folder: the CLI.
    func openModelWithOutsider() throws -> (model: TasksModel, outsider: TaskStore, stop: () -> Void) {
        let folder = root.appending(path: "Tasks", directoryHint: .isDirectory)
        let model = TasksModel(store: try TaskStore.withFilters(root: folder.path), folder: folder)
        model.list = .filter(model.filters[0].id)
        let following = Task { await model.followChangesFromOutside() }
        return (model, try TaskStore.open(root: folder.path), { following.cancel() })
    }

    @Test func aTaskCreatedOutsideAppears() async throws {
        let (model, outsider, stop) = try openModelWithOutsider()
        defer { stop() }

        _ = try outsider.create(title: "From the CLI", priority: 4, tags: [])

        #expect(await eventually { model.tasks.map(\.title) == ["From the CLI"] })
    }

    @Test func aTaskChangedOutsideUpdatesItsRow() async throws {
        let (model, outsider, stop) = try openModelWithOutsider()
        defer { stop() }
        #expect(model.add(title: "Old"))

        let id = model.tasks[0].id
        _ = try outsider.edit(id: id, title: "New", description: "", priority: 4, tags: [], due: nil)

        #expect(await eventually { model.tasks.map(\.title) == ["New"] })
    }

    @Test func aTaskDeletedOutsideLeavesTheList() async throws {
        let (model, _, stop) = try openModelWithOutsider()
        defer { stop() }
        #expect(model.add(title: "Gone"))

        try FileManager.default.removeItem(
            at: root.appending(path: "Tasks/\(model.tasks[0].id).md"))

        #expect(await eventually { model.tasks.isEmpty })
    }

    @Test func theAppsOwnWritesLeaveTheListAsItIs() async throws {
        let (model, _, stop) = try openModelWithOutsider()
        defer { stop() }
        #expect(model.add(title: "Mine"))
        let before = model.tasks.map(\.id)

        try await Task.sleep(for: .milliseconds(300))

        #expect(model.tasks.map(\.id) == before)
    }

    @Test func aTaskIsAddedWithTheTitleAndPriorityOfQuickAdd() throws {
        let model = try openModel()
        let quickAdd = TaskQuickAdd()
        quickAdd.replace(start: 0, end: 0, with: "Fix login p1 ")
        #expect(model.add(title: quickAdd.title(), priority: quickAdd.priority() ?? 4, tags: quickAdd.tags()))
        #expect(model.tasks.map(\.title) == ["Fix login"])
        #expect(model.tasks.map(\.priority) == [1])
    }

    @Test func aPriorityPickedAfterAShortcutWinsAndAShortcutTypedAfterThePickWins() throws {
        let model = try openModel()
        let quickAdd = TaskQuickAdd()
        quickAdd.replace(start: 0, end: 0, with: "Fix p1")
        quickAdd.ignorePriority()  // the Priority menu was used
        #expect(model.add(quickAdd, description: "", priority: 3, tags: []))
        quickAdd.replace(start: 0, end: 6, with: "Call p2")
        #expect(model.add(quickAdd, description: "", priority: 3, tags: []))
        #expect(model.tasks.map(\.priority).sorted() == [2, 3])
    }

    @Test func aNewTaskGetsThePickedTagsAndTheShortcutTags() throws {
        let model = try openModel()
        let quickAdd = TaskQuickAdd()
        quickAdd.replace(start: 0, end: 0, with: "Fix @bug @home")
        #expect(model.add(quickAdd, description: "", priority: 4, tags: ["home", "ui"]))
        #expect(Set(model.tasks[0].tags.map(\.name)) == ["home", "ui", "bug"])
    }

    private let june3 = Due(date: Day(year: 2025, month: 6, day: 3), time: nil)

    @Test func aDueDateIsSavedByTheSheetAndClearedWithNil() throws {
        let model = try openModel()
        #expect(model.add(title: "Pay rent", due: june3))
        let task = model.tasks[0]
        #expect(task.due == june3)

        let timed = Due(date: june3.date, time: TimeOfDay(hour: 14, minute: 0, offsetMinutes: 120))
        #expect(model.edit(task, title: "Pay rent", description: "", priority: 4, tags: [], due: timed))
        #expect(model.tasks[0].due == timed)

        // Priority and Tag changes from the row keep it.
        model.setPriority(model.tasks[0], to: 1)
        model.toggleTag(model.tasks[0], "home")
        #expect(model.tasks[0].due == timed)

        #expect(model.edit(model.tasks[0], title: "Pay rent", description: "", priority: 1, tags: ["home"], due: nil))
        #expect(model.tasks[0].due == nil)
    }

    @Test func aSubtaskIsAddedWithADueDateAndAnImpossibleOneIsRefused() throws {
        let model = try openModel()
        model.add(title: "Parent")
        #expect(model.addSubtask(title: "Child", due: june3, under: model.tasks[0]))
        #expect(model.tasks.first { $0.title == "Child" }?.due == june3)
        let impossible = Due(date: Day(year: 2025, month: 2, day: 30), time: nil)
        #expect(!model.addSubtask(title: "Bad", due: impossible, under: model.tasks[0]))
        #expect(!model.add(title: "Bad", due: impossible))
    }

    @Test func aDueShortcutSetsTheDueDateOfANewTaskAndLeavesTheTitle() throws {
        let model = try openModel()
        let quickAdd = TaskQuickAdd()
        quickAdd.replace(start: 0, end: 0, with: "Call mom tom 14:00 ")
        #expect(model.add(quickAdd, description: "", priority: 4, tags: []))
        let task = model.tasks[0]
        #expect(task.title == "Call mom")
        let tomorrow = Calendar.current.date(byAdding: .day, value: 1, to: .now)!
        #expect(task.due?.date == Due(moment: tomorrow, withTime: false).date)
        #expect(task.due?.time?.hour == 14 && task.due?.time?.minute == 0)
    }

    @Test func aDueShortcutIsCommittedFromTheEditSheetInOneWrite() throws {
        let model = try openModel()
        model.add(title: "Pay rent", due: june3)
        let quickAdd = TaskQuickAdd.fromTitle(title: "Pay rent")
        quickAdd.replace(start: 8, end: 8, with: " 2030-05-06 p1")
        let saved = try #require(
            model.commit(quickAdd, to: model.tasks[0], description: "", priority: 4, tags: [], due: june3))
        #expect(saved.due == Due(date: Day(year: 2030, month: 5, day: 6), time: nil))
        #expect(saved.priority == 1)
        #expect(saved.title == "Pay rent")
    }

    private func fileExists(_ reference: String) -> Bool {
        FileManager.default.fileExists(atPath: root.appending(path: "Tasks/\(reference)").path)
    }

    private var png: Data { TestImages.png(width: 2, height: 2, color: { _, _ in TestImages.blue }) }

    @Test func aPictureIsKeptAsAnImageAndReadBack() throws {
        let model = try openModel()
        let reference = try #require(model.addAttachment(png))
        #expect(reference.hasSuffix(".png"))
        #expect(model.attachment(reference) == png)
        #expect(fileExists(reference))
        #expect(model.addAttachment(Data("text".utf8)) == nil)
        #expect(model.attachment("missing.png") == nil)
    }

    private func fixture(_ name: String) -> URL {
        URL(fileURLWithPath: #filePath).deletingLastPathComponent()
            .appending(path: "../../crates/base/tests/fixtures/\(name)").standardized
    }

    @Test func aVideoFileIsCopiedBesideTheTasksAndAnythingElseRefused() throws {
        let model = try openModel()
        let mp4 = try #require(model.addAttachment(file: fixture("small.mp4")))
        let mov = try #require(model.addAttachment(file: fixture("small.mov")))
        #expect(mp4.hasSuffix(".mp4") && mov.hasSuffix(".mov"))
        #expect(model.attachment(mp4) == (try Data(contentsOf: fixture("small.mp4"))))
        #expect(
            model.attachments.file(mp4).map {
                FileManager.default.contentsEqual(atPath: $0.path, andPath: fixture("small.mp4").path)
            } == true)
        #expect(model.attachments.file("aaaaaaaaaaaa.mp4") == nil)
        #expect(model.addAttachment(file: fixture("not-a-video.txt")) == nil)
        #expect(model.addAttachment(file: fixture("missing.mp4")) == nil)
        model.releaseAttachments()
        #expect(!fileExists(mp4) && !fileExists(mov))
    }

    @Test func anImageRemovedFromTheDescriptionIsDeletedOnRelease() throws {
        let model = try openModel()
        let started = try #require(model.addAttachment(png))
        #expect(model.add(title: "a", description: "![](\(started))"))
        model.startEditing(model.tasks[0])
        let added = try #require(model.addAttachment(png))
        model.edit(model.tasks[0], title: "a", description: "![](\(added))", priority: 4, tags: [], due: nil)
        model.edit(model.tasks[0], title: "a", description: "", priority: 4, tags: [], due: nil)
        model.releaseAttachments()
        #expect(!fileExists(started))
        #expect(!fileExists(added))
    }

    @Test func anImageStillShownSurvivesRelease() throws {
        let model = try openModel()
        let image = try #require(model.addAttachment(png))
        #expect(model.add(title: "a", description: "![](\(image))"))
        model.startEditing(model.tasks[0])
        model.releaseAttachments()
        #expect(fileExists(image))
    }

    @Test func imagesPastedIntoANewTaskAreDeletedOnCancel() throws {
        let model = try openModel()
        let image = try #require(model.addAttachment(png))
        model.releaseAttachments()
        #expect(!fileExists(image))
    }

    @Test func aTaskAddedKeepsItsImagesAndLosesTheOnesRemovedAgain() throws {
        let model = try openModel()
        let shown = try #require(model.addAttachment(png))
        let removed = try #require(model.addAttachment(png))
        #expect(model.add(title: "a", description: "![](\(shown))"))
        model.releaseAttachments()
        #expect(fileExists(shown))
        #expect(!fileExists(removed))
    }

    @Test func aTaskIsAddedWithTheTagsOfQuickAddCreatingNewOnes() throws {
        let model = try openModel()
        let quickAdd = TaskQuickAdd()
        quickAdd.replace(start: 0, end: 0, with: "Fix login @bug @ui/nav @bug")
        #expect(model.add(title: quickAdd.title(), priority: quickAdd.priority() ?? 4, tags: quickAdd.tags()))
        #expect(model.tasks.map(\.title) == ["Fix login"])
        #expect(model.tasks[0].tags.map(\.name) == ["bug", "ui/nav"])
        #expect(model.allTags.map(\.name) == ["bug", "ui/nav"])
    }

    @Test func aSubtaskIsAddedWithThePriorityOfQuickAdd() throws {
        let model = try openModel()
        #expect(model.add(title: "Parent"))
        let quickAdd = TaskQuickAdd()
        quickAdd.replace(start: 0, end: 0, with: "p2 Child")
        #expect(
            model.addSubtask(
                title: quickAdd.title(), priority: quickAdd.priority() ?? 4, tags: quickAdd.tags(),
                under: model.tasks[0]
            ))
        #expect(model.tasks.map(\.title) == ["Parent", "Child"])
        #expect(model.tasks.map(\.priority) == [4, 2])
    }

    @Test func aNewTaskInAFilterStartsWithItsRequiredTagsAsShortcuts() throws {
        let model = try openModel()
        model.addFilter(title: "Zeta", query: "@backlog")
        model.list = .filter(model.filters.first { $0.title == "Zeta" }!.id)
        let quickAdd = model.newQuickAdd()
        #expect(quickAdd.text() == "@backlog ")
        #expect(quickAdd.tags() == ["backlog"])
        model.list = .filters
        #expect(model.newQuickAdd().text() == "")
    }

    @Test func aTitleOfOnlyShortcutsIsRefusedLikeAnEmptyOne() throws {
        let model = try openModel()
        let quickAdd = TaskQuickAdd()
        quickAdd.replace(start: 0, end: 0, with: "p1")
        #expect(!model.add(title: quickAdd.title(), priority: quickAdd.priority() ?? 4))
        #expect(model.tasks.isEmpty)
    }

    @Test func everyTagIsListedAlphabeticallyEvenOneNoTaskCarriesAnyMore() throws {
        let model = try openModel()
        #expect(model.allTags.isEmpty)
        #expect(model.add(title: "Buy milk"))
        let task = model.tasks[0]
        model.edit(task, title: "Buy milk", description: "", priority: 4, tags: ["work/x", "home"], due: nil)
        model.edit(task, title: "Buy milk", description: "", priority: 4, tags: ["work/x"], due: nil)
        #expect(model.allTags.map(\.name) == ["home", "work/x"])
    }

    @Test func tagsAreListedByRelevanceAndAResetPutsOneLast() throws {
        let model = try openModel()
        #expect(model.add(title: "One"))
        #expect(model.add(title: "Two"))
        model.edit(model.tasks[0], title: "One", description: "", priority: 4, tags: ["home", "work"], due: nil)
        model.edit(model.tasks[1], title: "Two", description: "", priority: 4, tags: ["work"], due: nil)
        #expect(model.allTags.map(\.name) == ["work", "home"])
        #expect(model.allTags.map(\.relevance) == [2, 1])
        model.resetTagRelevance("work")
        #expect(model.allTags.map(\.name) == ["home", "work"])
        #expect(model.suggestTags("", leaveOut: []).matches == ["home", "work"])
    }

    @Test func aTagColorShowsInTheOpenListAtOnceAndDefaultResetsIt() throws {
        let model = try openModel()
        #expect(model.add(title: "Buy milk"))
        model.edit(model.tasks[0], title: "Buy milk", description: "", priority: 4, tags: ["home", "work"], due: nil)
        #expect(model.tasks[0].tags.map(\.color) == [nil, nil])
        model.setTagColor("work", to: "#d0021b")
        #expect(model.tasks[0].tags.map(\.color) == [nil, "#d0021b"])
        #expect(model.allTags.map(\.color) == [nil, "#d0021b"])
        #expect(try openModel().allTags.map(\.color) == [nil, "#d0021b"])
        model.setTagColor("work", to: nil)
        #expect(model.tasks[0].tags.map(\.color) == [nil, nil])
    }

    @Test func deletingATagRemovesItFromEveryTaskAndForgetsItsColor() throws {
        let model = try openModel()
        #expect(model.add(title: "Buy milk"))
        model.edit(model.tasks[0], title: "Buy milk", description: "", priority: 4, tags: ["home", "work"], due: nil)
        model.setTagColor("work", to: "#d0021b")
        model.deleteTag("work")
        #expect(model.tasks[0].tags.map(\.name) == ["home"])
        #expect(model.allTags.map(\.name) == ["home"])
        model.edit(model.tasks[0], title: "Buy milk", description: "", priority: 4, tags: ["home", "work"], due: nil)
        #expect(model.allTags.map(\.color) == [nil, nil])
        #expect(try openModel().allTags.map(\.name) == ["home", "work"])
    }

    /// Notes and Bookmarks on the same Tags file as `openModel`'s Tasks.
    func openOtherContexts() throws -> (notes: NotesModel, bookmarks: BookmarksModel) {
        (
            NotesModel(store: try NoteStore.open(root: root.appending(path: "Notes").path)),
            BookmarksModel(store: try BookmarkStore.open(root: root.appending(path: "Bookmarks").path))
        )
    }

    @Test func renamingATagReachesNotesAndBookmarksInPlaceOfTheOldName() throws {
        let model = try openModel()
        let (notes, bookmarks) = try openOtherContexts()
        #expect(model.add(title: "Buy milk"))
        model.edit(model.tasks[0], title: "Buy milk", description: "", priority: 4, tags: ["wrok"], due: nil)
        notes.add()
        let note = try #require(notes.openID)
        notes.setTags(["home", "wrok"], of: note)
        let details = Details(title: "T", site: "", cover: nil, excerpt: "", author: "", published: "")
        let saved = try bookmarks.store.save(
            address: "https://example.com/a", details: details, title: "", tags: ["wrok", "home"], article: nil,
            images: [:])
        notes.tagFilter = "wrok"
        bookmarks.tagFilter = "wrok"

        #expect(model.renameTag("wrok", to: "work", notes: notes, bookmarks: bookmarks))

        #expect(model.tasks[0].tags.map(\.name) == ["work"])
        #expect(notes.note(id: note)?.tags == ["home", "work"] && notes.tagFilter == "work")
        #expect(bookmarks.bookmarks.first { $0.id == saved.bookmark.id }?.tags == ["work", "home"])
        #expect(bookmarks.tagFilter == "work" && bookmarks.shown.count == 1)
    }

    @Test func renamingATagMovesItOnEveryTaskAndKeepsItsColorAndRelevance() throws {
        let model = try openModel()
        let (notes, bookmarks) = try openOtherContexts()
        #expect(model.add(title: "Buy milk"))
        model.edit(model.tasks[0], title: "Buy milk", description: "", priority: 4, tags: ["home", "wrok"], due: nil)
        model.setTagColor("wrok", to: "#d0021b")
        #expect(model.renameTag("wrok", to: "work", notes: notes, bookmarks: bookmarks))
        #expect(model.tasks[0].tags.map(\.name) == ["home", "work"])
        #expect(model.allTags.map(\.name) == ["home", "work"])
        #expect(model.allTags.map(\.color) == [nil, "#d0021b"])
        #expect(model.allTags.map(\.relevance) == [1, 1])
        #expect(try openModel().allTags.map(\.name) == ["home", "work"])
    }

    @Test func renamingATagOntoAnExistingOneMergesKeepingItsColorAndSummingRelevance() throws {
        let model = try openModel()
        let (notes, bookmarks) = try openOtherContexts()
        #expect(model.add(title: "Buy milk"))
        model.edit(model.tasks[0], title: "Buy milk", description: "", priority: 4, tags: ["wrok", "work"], due: nil)
        model.setTagColor("wrok", to: "#d0021b")
        model.setTagColor("work", to: "#00ff00")
        #expect(model.mergesTag("work") && !model.mergesTag("job"))
        #expect(model.canRenameTag("wrok", to: "work"))

        #expect(model.renameTag("wrok", to: "work", notes: notes, bookmarks: bookmarks))

        #expect(model.tasks[0].tags.map(\.name) == ["work"])
        #expect(model.allTags.map(\.name) == ["work"])
        #expect(model.allTags.map(\.color) == ["#00ff00"])
        #expect(model.allTags.map(\.relevance) == [2])
    }

    @Test func renamingATagToAnInvalidOrUnchangedNameChangesNothing() throws {
        let model = try openModel()
        let (notes, bookmarks) = try openOtherContexts()
        #expect(model.add(title: "Buy milk"))
        model.edit(model.tasks[0], title: "Buy milk", description: "", priority: 4, tags: ["home", "work"], due: nil)
        for new in ["", "Bad Name", "work"] {
            #expect(!model.canRenameTag("work", to: new))
            #expect(!model.renameTag("work", to: new, notes: notes, bookmarks: bookmarks))
        }
        #expect(model.canRenameTag("work", to: "job"))
        #expect(!model.renameTag("unknown", to: "other", notes: notes, bookmarks: bookmarks))
        #expect(model.tasks[0].tags.map(\.name) == ["home", "work"])
    }

    @Test func cancellingTheDeleteConfirmationChangesNothing() throws {
        let model = try openModel()
        #expect(model.add(title: "Buy milk"))
        model.edit(model.tasks[0], title: "Buy milk", description: "", priority: 4, tags: ["work"], due: nil)
        var delete = TagDeletion()
        delete.ask(for: "work")
        #expect(delete.pending == "work")
        delete.cancel()
        #expect(delete.pending == nil)
        #expect(model.allTags.map(\.name) == ["work"])
        #expect(model.tasks[0].tags.map(\.name) == ["work"])
    }

    @Test func aTagColorRoundTripsThroughAColor() {
        #expect(Color(tagColor: "#d0021b")?.tagColor == "#d0021b")
        #expect(Color(tagColor: "red") == nil)
    }

    @Test func aNewTaskAppearsInTheListItWasAddedTo() throws {
        let model = try openModel()
        #expect(model.add(title: "Buy milk"))
        #expect(model.tasks.map(\.title) == ["Buy milk"])
    }

    @Test func aTaskThatSyncWroteAppearsOnceTheListIsToldSoAndOneItDeletedLeaves() throws {
        let model = try openModel()
        let file = root.appending(path: "Tasks/aaaaaaaaaaaa.md")
        try
            "---\nid: aaaaaaaaaaaa\ntitle: From afar\npriority: 4\nstate: active\norder: 1\nupdated: 2024-01-01T00:00:00Z\n---\n"
            .write(to: file, atomically: true, encoding: .utf8)
        #expect(model.tasks.isEmpty)
        model.syncDidChange()
        #expect(model.tasks.map(\.title) == ["From afar"])
        try FileManager.default.removeItem(at: file)
        model.syncDidChange()
        #expect(model.tasks.isEmpty)
    }

    @Test func aClosedTaskLeavesAtOnceAndIsDeletedOnCommit() throws {
        let model = try openModel()
        model.add(title: "Buy milk")
        model.close(model.tasks[0], as: .done)
        #expect(model.tasks.isEmpty && model.pendingCloses == [.done])
        #expect(try openModel().tasks.map(\.title) == ["Buy milk"])  // nothing saved yet
        model.commit()
        #expect(model.tasks.isEmpty && model.pendingCloses.isEmpty)
        #expect(try openModel().tasks.isEmpty)
    }

    @Test func markingDoneClosesTheTaskAndItsSubtasksAtOnceWithNothingToRevert() throws {
        let model = try openModel()
        model.add(title: "Parent")
        let parent = model.tasks[0]
        model.addSubtask(title: "Child", under: parent)
        model.startEditing(parent)
        #expect(model.open(id: model.subtasks(of: parent.id)[0].id))
        model.markDone(id: parent.id)
        #expect(model.tasks.isEmpty && model.pendingCloses.isEmpty && model.editing.isEmpty)
        #expect(try openModel().tasks.isEmpty)
        model.markDone(id: "gone")  // quiet
    }

    @Test func closesPileUpAndRevertBringsThemAllBack() throws {
        let model = try openModel()
        for title in ["a", "b", "c"] { model.add(title: title) }
        model.close(model.tasks[0], as: .done)
        model.close(model.tasks[0], as: .rejected)
        #expect(model.tasks.map(\.title) == ["c"] && model.pendingCloses == [.done, .rejected])
        model.revert()
        #expect(model.tasks.map(\.title) == ["a", "b", "c"] && model.pendingCloses.isEmpty)
        model.commit()
        #expect(try openModel().tasks.count == 3)
    }

    @Test func closingTheTaskOfTheSheetTakesItOffTheStack() throws {
        let model = try openModel()
        model.add(title: "a")
        model.addSubtask(title: "sub", under: model.tasks[0])
        model.startEditing(model.tasks[0])
        model.open(id: model.tasks[1].id)
        model.close(model.tasks[1], as: .done)
        #expect(model.editing == [model.tasks[0].id])
        model.close(model.tasks[0], as: .rejected)
        #expect(model.editing.isEmpty)
    }

    @Test func aCloseIsCommittedWhenItsToastGoesAway() async throws {
        let model = TasksModel(
            store: try TaskStore.withFilters(
                root: root.appending(path: "Tasks").path),
            revertWindow: .milliseconds(20))
        model.list = .filter(model.filters[0].id)
        model.add(title: "Gone")
        model.close(model.tasks[0], as: .rejected)
        try await Task.sleep(for: .milliseconds(300))
        #expect(model.pendingCloses.isEmpty)
        #expect(try openModel().tasks.isEmpty)
    }

    @Test func keepsTheDescriptionsMarkdownAsTyped() throws {
        let model = try openModel()
        let text = "## Shops\n- *a* [b](https://c.d)\n1. x\n1. y\n```\n`z`\n```"
        #expect(model.add(title: "Buy milk", description: text))
        #expect(model.tasks.map(\.description) == [text])
        #expect(model.edit(model.tasks[0], title: "Buy milk", description: text, priority: 4, tags: [], due: nil))
        #expect(model.tasks.map(\.description) == [text])
    }

    @Test func addsATaskWithADescription() throws {
        let model = try openModel()
        #expect(model.add(title: "Buy milk", description: "Two litres"))
        #expect(model.tasks.map(\.description) == ["Two litres"])
        #expect(model.addSubtask(title: "Oat", description: "Barista", under: model.tasks[0]))
        #expect(model.tasks.map(\.description) == ["Two litres", "Barista"])
    }

    @Test func anEmptyTitleAddsNothing() throws {
        let model = try openModel()
        #expect(!model.add(title: "  \n"))
        #expect(model.tasks.isEmpty)
    }

    @Test func tasksStayAcrossLaunches() throws {
        try openModel().add(title: "Kept")
        #expect(try openModel().tasks.map(\.title) == ["Kept"])
    }

    @Test func openingBlockersStacksTasksAndBackPopsThem() throws {
        let model = try openModel()
        model.add(title: "b")
        model.add(title: "a")
        let (a, b) = (model.tasks[1], model.tasks[0])
        model.setBlockedBy(a, to: [b.id])
        model.startEditing(model.tasks[1])
        #expect(model.open(id: model.tasks[1].blockedBy[0].id))
        #expect(model.editing == [a.id, b.id])
        model.back()
        #expect(model.editing == [a.id])
        model.closeEditing()
        #expect(model.editing.isEmpty)
    }

    @Test func aSubtaskOpensOnTopOfItsParentAndMixesWithBlockers() throws {
        let model = try openModel()
        model.add(title: "p")
        let p = model.tasks[0]
        model.addSubtask(title: "s", under: p)
        let s = model.subtasks(of: p.id)[0]
        model.startEditing(p)
        #expect(model.open(id: s.id))
        #expect(model.editing == [p.id, s.id])
        model.back()
        #expect(model.editing == [p.id])
    }

    @Test func aSubtasksParentOpensOnTopOrGoesBackWhenJustBelow() throws {
        let model = try openModel()
        model.add(title: "p")
        let p = model.tasks[0]
        model.addSubtask(title: "s", under: p)
        let s = model.subtasks(of: p.id)[0]
        model.startEditing(s)
        #expect(model.open(id: p.id))
        #expect(model.editing == [s.id, p.id])
        #expect(model.open(id: s.id))
        #expect(model.editing == [s.id])
    }

    @Test func subtasksAddedInARowKeepTheirOrder() throws {
        let model = try openModel()
        model.add(title: "p")
        let p = model.tasks[0]
        for title in ["one", "two", "three"] { model.addSubtask(title: title, under: p) }
        model.addSubtask(title: "nested", under: model.subtasks(of: p.id)[0])
        model.addSubtask(title: "four", under: p)
        #expect(model.subtasks(of: p.id).map(\.title) == ["one", "two", "three", "four"])
        #expect(model.editing.isEmpty)
    }

    @Test func subtasksAreTheDirectOpenOnesInListOrder() throws {
        let model = try openModel()
        model.add(title: "p")
        let p = model.tasks[0]
        model.addSubtask(title: "rejected", under: p)
        model.addSubtask(title: "deep", under: model.subtasks(of: p.id)[0])
        model.addSubtask(title: "kept", under: p)
        model.close(model.subtasks(of: p.id)[0], as: .rejected)
        model.commit()
        #expect(model.subtasks(of: p.id).map(\.title) == ["kept"])
        #expect(model.subtasks(of: p.id).first?.parentTitle == "p")
        #expect(model.subtasks(of: "unknown").isEmpty)
    }

    @Test func aSubtaskIsDoneRevertedAndRejectedInItsParentsSection() throws {
        let model = try openModel()
        model.add(title: "p")
        let p = model.tasks[0]
        for title in ["a", "b"] { model.addSubtask(title: title, under: p) }
        model.addSubtask(title: "deep", under: model.subtasks(of: p.id)[0])

        model.close(model.subtasks(of: p.id)[0], as: .done)
        #expect(model.subtasks(of: p.id).map(\.title) == ["b"])
        #expect(model.task(id: p.id)?.openSubtasks == 1)

        model.revert()
        #expect(model.subtasks(of: p.id).map(\.title) == ["a", "b"])
        #expect(model.task(id: p.id)?.openSubtasks == 2)

        model.close(model.subtasks(of: p.id)[0], as: .rejected)
        #expect(model.subtasks(of: p.id).map(\.title) == ["b"])
        #expect(model.task(id: p.id)?.openSubtasks == 1)
        #expect(model.tasks.map(\.title) == ["p", "b"])  // "a" and its Subtask "deep" went together
    }

    @Test func aBlockerOutsideTheListShownOpensWithoutChangingTheListShown() throws {
        let model = try openModel()
        model.add(title: "far", tags: ["far"])
        model.add(title: "a")
        let farTask = model.tasks[0]
        model.addFilter(title: "Near", query: "!@far")
        let near = TasksList.filter(model.filters.last!.id)
        model.list = near
        model.setBlockedBy(model.tasks[0], to: [farTask.id])
        model.startEditing(model.tasks[0])
        #expect(model.open(id: model.tasks[0].blockedBy[0].id))
        #expect(model.editing.last == farTask.id)
        #expect(model.list == near)
    }

    @Test func aClosedBlockerAndAnEmptyTitleRefuseOpening() throws {
        let model = try openModel()
        model.add(title: "b")
        model.add(title: "a")
        let (a, b) = (model.tasks[1], model.tasks[0])
        model.setBlockedBy(a, to: [b.id])
        model.startEditing(a)
        model.edit(a, title: " ", description: "", priority: 4, tags: [], due: nil)
        #expect(!model.open(id: b.id))
        model.edit(a, title: "a", description: "", priority: 4, tags: [], due: nil)
        #expect(model.open(id: b.id))
        model.back()
        model.close(model.tasks[0], as: .rejected)
        model.commit()
        #expect(!model.open(id: b.id))
        #expect(model.editing == [a.id])
    }

    @Test func backIsRefusedWhileTheTitleOnTopIsEmptyAndShowsTheLatestSavedState() throws {
        let model = try openModel()
        model.add(title: "b")
        model.add(title: "a")
        let (a, b) = (model.tasks[1], model.tasks[0])
        model.setBlockedBy(a, to: [b.id])
        model.startEditing(a)
        model.open(id: model.tasks[1].blockedBy[0].id)
        model.edit(b, title: "", description: "", priority: 4, tags: [], due: nil)
        model.back()
        #expect(model.editing == [a.id, b.id])
        model.edit(b, title: "b2", description: "", priority: 4, tags: [], due: nil)
        model.back()
        #expect(model.task(id: a.id)?.blockedBy.map(\.title) == ["b2"])
    }

    @Test func aBlockerIsSavedToo() throws {
        let model = try openModel()
        model.add(title: "far")
        model.add(title: "a")
        let far = model.tasks[0]
        model.setBlockedBy(model.tasks[1], to: [far.id])
        model.edit(far, title: "far2", description: "", priority: 4, tags: [], due: nil)
        #expect(model.task(id: far.id)?.title == "far2")
    }

    @Test func editingChangesTheRowAndStaysAcrossLaunches() throws {
        let model = try openModel()
        model.add(title: "Buy milk")
        #expect(
            model.edit(
                model.tasks[0], title: "Buy oat milk", description: "Two litres", priority: 1, tags: [], due: nil))
        #expect(model.tasks.map(\.title) == ["Buy oat milk"])
        #expect(model.tasks.map(\.description) == ["Two litres"])
        #expect(model.tasks.map(\.priority) == [1])
        #expect(try openModel().tasks.map(\.priority) == [1])
    }

    @Test func committingQuickAddAppliesTheShortcutsAndLeavesThemOutOfTheTitle() throws {
        let model = try openModel()
        model.add(title: "Fix login", priority: 3, tags: ["home"])
        let quickAdd = TaskQuickAdd.fromTitle(title: "Fix login")
        quickAdd.replace(start: 9, end: 9, with: " p1 @bug")
        let saved = model.commit(quickAdd, to: model.tasks[0], description: "", priority: 3, tags: ["home"], due: nil)
        #expect(saved?.title == "Fix login")
        #expect(saved?.priority == 1)
        #expect(saved?.tags.map(\.name) == ["home", "bug"])
    }

    @Test func aSavedTitleStaysAsItIsWhenCommitted() throws {
        let model = try openModel()
        model.add(title: "Ship p1 @bug", priority: 3)
        let quickAdd = TaskQuickAdd.fromTitle(title: "Ship p1 @bug")
        let saved = model.commit(quickAdd, to: model.tasks[0], description: "", priority: 3, tags: [], due: nil)
        #expect(saved?.title == "Ship p1 @bug")
        #expect(saved?.priority == 3)
        #expect(saved?.tags.isEmpty == true)
    }

    @Test func thePickerOverridesAPendingPriorityShortcutButALaterOneWins() throws {
        let model = try openModel()
        model.add(title: "Fix", priority: 4)
        let quickAdd = TaskQuickAdd.fromTitle(title: "Fix")
        quickAdd.replace(start: 3, end: 3, with: " p1")
        quickAdd.ignorePriority()  // the picker was used
        var saved = model.commit(quickAdd, to: model.tasks[0], description: "", priority: 3, tags: [], due: nil)
        #expect(saved?.title == "Fix p1")
        #expect(saved?.priority == 3)
        quickAdd.replace(start: 6, end: 6, with: " p2 ")
        saved = model.commit(quickAdd, to: model.tasks[0], description: "", priority: 3, tags: [], due: nil)
        #expect(saved?.title == "Fix p1")
        #expect(saved?.priority == 2)
    }

    @Test func committingOnlyShortcutsChangesNothing() throws {
        let model = try openModel()
        model.add(title: "Fix", priority: 4)
        let quickAdd = TaskQuickAdd.fromTitle(title: "")
        quickAdd.replace(start: 0, end: 0, with: "p1 @bug ")
        #expect(model.commit(quickAdd, to: model.tasks[0], description: "", priority: 4, tags: [], due: nil) == nil)
        #expect(model.tasks[0].priority == 4)
    }

    @Test func editingToAnEmptyTitleKeepsTheOldTitleAndSavesTheRest() throws {
        let model = try openModel()
        model.add(title: "Keep")
        #expect(model.edit(model.tasks[0], title: " ", description: "x", priority: 1, tags: [], due: nil))
        #expect(model.tasks.map(\.title) == ["Keep"])
        #expect(model.tasks.map(\.description) == ["x"])
        #expect(try openModel().tasks.map(\.title) == ["Keep"])
    }

    @Test func aTitleWithSurroundingSpacesIsSavedTrimmed() throws {
        let model = try openModel()
        model.add(title: "t")
        #expect(model.edit(model.tasks[0], title: "  Spaced  ", description: "", priority: 4, tags: [], due: nil))
        #expect(try openModel().tasks.map(\.title) == ["Spaced"])
    }

    @Test func anEditKeepsTheLastSavedTitleEvenFromAStaleTask() throws {
        let model = try openModel()
        model.add(title: "Old")
        let stale = model.tasks[0]
        model.edit(stale, title: "New", description: "", priority: 4, tags: ["a"], due: nil)
        #expect(model.edit(stale, title: "", description: "", priority: 4, tags: [], due: nil))
        #expect(model.tasks.map(\.title) == ["New"])
        #expect(model.tasks[0].tags.isEmpty)
    }

    @Test func tagsAreAddedAndRemovedOnSave() throws {
        let model = try openModel()
        model.add(title: "t")
        #expect(
            model.edit(model.tasks[0], title: "t", description: "", priority: 4, tags: ["home", "work/x"], due: nil))
        #expect(model.tasks[0].tags.map(\.name) == ["home", "work/x"])
        #expect(model.edit(model.tasks[0], title: "t", description: "", priority: 4, tags: ["work/x"], due: nil))
        #expect(try openModel().tasks[0].tags.map(\.name) == ["work/x"])
    }

    @Test func anInvalidTagSavesNothing() throws {
        let model = try openModel()
        model.add(title: "t")
        #expect(!model.edit(model.tasks[0], title: "new", description: "", priority: 4, tags: ["Bad"], due: nil))
        #expect(model.tasks[0].title == "t")
    }

    @Test func knownTagsAreSuggestedByPrefixThenAnywhere() throws {
        let model = try openModel()
        model.add(title: "t")
        model.edit(
            model.tasks[0], title: "t", description: "", priority: 4, tags: ["home", "work", "network"], due: nil)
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
        let model = try openModel()
        model.add(title: "Parent")
        #expect(model.addSubtask(title: "Child", under: model.tasks[0]))
        #expect(!model.addSubtask(title: " ", under: model.tasks[0]))
        #expect(model.tasks.map(\.title) == ["Parent", "Child"])
        #expect(model.tasks.map(\.parentTitle) == [nil, "Parent"])
        #expect(model.tasks.map(\.openSubtasks) == [1, 0])
    }

    @Test func aTaskThatIsParentAndSubtaskHasBothMarkersAndOnlyOpenSubtasksAreCounted() throws {
        let model = try openModel()
        model.add(title: "Parent")
        model.addSubtask(title: "Child", under: model.tasks[0])
        model.addSubtask(title: "Grandchild", under: model.tasks[1])
        model.close(model.tasks[2], as: .done)
        model.commit()
        #expect(model.tasks.map(\.title) == ["Parent", "Child"])
        #expect(model.tasks[1].parentTitle == "Parent")
        #expect(model.tasks[1].openSubtasks == 0)
    }

    @Test func closingAParentClosesItsSubtasksAndRevertBringsThemBack() throws {
        let model = try openModel()
        model.add(title: "Parent")
        model.addSubtask(title: "Child", under: model.tasks[0])
        model.close(model.tasks[0], as: .done)
        #expect(model.tasks.isEmpty)
        model.revert()
        #expect(model.tasks.map(\.title) == ["Parent", "Child"])
    }

    @Test func aClosedSubtaskLeavesTheList() throws {
        let model = try openModel()
        model.add(title: "Parent")
        model.addSubtask(title: "Child", under: model.tasks[0])
        model.close(model.tasks[1], as: .rejected)
        model.commit()
        #expect(model.tasks.map(\.title) == ["Parent"])
    }

    @Test func aTaskIsDraggedBeforeAnotherAndToTheEnd() throws {
        let model = try openModel()
        for title in ["a", "b", "c"] { model.add(title: title) }
        model.move(model.tasks[2].id, before: model.tasks[0].id)
        #expect(model.tasks.map(\.title) == ["c", "a", "b"])
        model.move(model.tasks[0].id, before: nil)
        #expect(model.tasks.map(\.title) == ["a", "b", "c"])
        #expect(try openModel().tasks.map(\.title) == ["a", "b", "c"])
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

    @Test func aTaskDroppedOnARowOfItsGroupMovesOrBecomesASubtask() throws {
        let model = try openModel()
        for title in ["a", "b", "c"] { model.add(title: title) }
        let (a, b, c) = (model.tasks[0].id, model.tasks[1].id, model.tasks[2].id)
        model.drop(a, on: b, at: .after)
        #expect(model.tasks.map(\.title) == ["b", "a", "c"])
        model.drop(a, on: b, at: .before)
        #expect(model.tasks.map(\.title) == ["a", "b", "c"])
        model.drop(a, on: nil, at: .before)
        #expect(model.tasks.map(\.title) == ["b", "c", "a"])
        model.drop(c, on: b, at: .onto)
        #expect(model.tasks.map(\.title) == ["b", "c", "a"])
        #expect(model.tasks[1].parent == b)
        model.drop(b, on: c, at: .onto)  // not onto its own Subtask
        #expect(model.tasks[0].parent == nil)
    }

    @Test func aTaskDroppedOntoAnotherBecomesItsSubtaskJustBelowIt() throws {
        let model = try openModel()
        for title in ["a", "b", "c"] { model.add(title: title, tags: ["x"]) }
        model.dropOnto(model.tasks[2], parent: model.tasks[0])
        #expect(model.tasks.map(\.title) == ["a", "c", "b"])
        #expect(model.tasks[1].parentTitle == "a")
        #expect(model.tasks[1].tags.map(\.name) == ["x"])
        // Not onto one of its own Subtasks.
        model.dropOnto(model.tasks[0], parent: model.tasks[1])
        #expect(model.tasks[0].parent == nil)
    }

    @Test func aSubtaskIsDraggedAboveItsParentAndKeepsIt() throws {
        let model = try openModel()
        model.add(title: "a")
        model.addSubtask(title: "b", under: model.tasks[0])
        let parent = model.tasks[0].id
        model.move(model.tasks[1].id, before: model.tasks[0].id)
        #expect(model.tasks.map(\.title) == ["b", "a"])
        #expect(model.tasks.map(\.parent) == [parent, nil])
    }

    @Test func aSubtaskIsDraggedAmongItsSiblings() throws {
        let model = try openModel()
        model.add(title: "p")
        model.add(title: "other")
        let p = model.tasks[0]
        for title in ["x", "y", "z"] { model.addSubtask(title: title, under: p) }
        model.moveSubtask(of: p.id, from: [2], to: 0)
        #expect(model.subtasks(of: p.id).map(\.title) == ["z", "x", "y"])
        model.moveSubtask(of: p.id, from: [0], to: 3)
        #expect(model.subtasks(of: p.id).map(\.title) == ["x", "y", "z"])
        #expect(model.subtasks(of: p.id).map(\.parent) == [p.id, p.id, p.id])
        #expect(try openModel().subtasks(of: p.id).map(\.title) == ["x", "y", "z"])
    }

    @Test func aSubtaskDraggedPastASiblingInAFilterChangesTheSheetOrder() throws {
        let model = try openModel()
        model.add(title: "p")
        let p = model.tasks[0]
        for title in ["x", "y"] { model.addSubtask(title: title, under: p) }
        #expect(model.tasks.map(\.title) == ["p", "x", "y"])
        model.move(model.tasks[2].id, before: model.tasks[1].id)
        #expect(model.tasks.map(\.title) == ["p", "y", "x"])
        #expect(model.subtasks(of: p.id).map(\.title) == ["y", "x"])
    }

    @Test func aTaskIsBlockedWhileATaskItIsBlockedByIsOpen() throws {
        let model = try openModel()
        for title in ["a", "b"] { model.add(title: title) }
        #expect(model.setBlockedBy(model.tasks[0], to: [model.tasks[1].id]))
        #expect(model.tasks.map(\.blocked) == [true, false])
        #expect(model.tasks[0].blockedBy.map(\.title) == ["b"])
        model.close(model.tasks[1], as: .done)
        model.commit()
        #expect(model.tasks.map(\.blocked) == [false])
    }

    @Test func aBlockedByIsRemovedAndRefusedWhenItClosesALoop() throws {
        let model = try openModel()
        for title in ["a", "b"] { model.add(title: title) }
        let (a, b) = (model.tasks[0], model.tasks[1])
        #expect(model.setBlockedBy(a, to: [b.id]))
        #expect(!model.setBlockedBy(model.tasks[1], to: [a.id]))
        #expect(model.setBlockedBy(model.tasks[0], to: []))
        #expect(model.tasks.map(\.blocked) == [false, false])
    }

    @Test func candidatesLeaveOutATaskThatWouldCloseALoop() throws {
        let model = try openModel()
        for title in ["a", "b"] { model.add(title: title) }
        model.setBlockedBy(model.tasks[1], to: [model.tasks[0].id])
        #expect(model.blockerCandidates(for: model.tasks[0]).isEmpty)
    }

    @Test func candidatesLeaveOutTheTaskItsParentItsSubtasksExistingBlockersAndLoops() throws {
        let model = try openModel()
        for title in ["a", "b"] { model.add(title: title) }
        model.add(title: "later")
        let (a, b) = (model.tasks[0], model.tasks[1])
        model.addSubtask(title: "sub", under: a)
        model.setBlockedBy(a, to: [b.id])
        #expect(model.blockerCandidates(for: a).map(\.title).sorted() == ["later"])
        #expect(model.blockerCandidates(for: b).map(\.title).sorted() == ["later", "sub"])
    }

    // MARK: Filters

    @Test func aQueryOffersKnownTagsAfterAtAndMarksUnknownOnes() throws {
        let model = try openModel()
        model.add(title: "t", tags: ["work", "network", "home"])
        #expect(model.suggestQueryTags("@a & !@w") == ["work", "network"])
        #expect(model.suggestQueryTags("@work ").isEmpty)
        #expect(TasksModel.completingQuery("@a & !@w", with: "work") == "@a & !@work")
        let check = model.checkQuery("@work | !@nope")
        #expect(check.problem == nil)
        #expect(check.unknown == ["nope"])
        #expect(TasksModel.allowedQueryText("@Work & !@Ho_me") == "@work & !@home")
    }

    @Test func aTaskAddedInAFilterGetsTheTagsItsQueryRequires() throws {
        let model = try openModelWithoutFilters()
        model.addFilter(title: "Work", query: "@work & !@review")
        model.addFilter(title: "Either", query: "@a | @b")
        model.addFilter(title: "All", query: "*")
        let ids = model.filters.map(\.id)
        model.list = .filter(ids[0])
        #expect(model.add(title: "A", tags: ["x", "work"]))
        #expect(model.tasks.map { $0.tags.map(\.name).sorted() } == [["work", "x"]])
        model.list = .filter(ids[1])
        model.add(title: "B")
        model.list = .filter(ids[2])
        model.add(title: "C")
        #expect(model.tasks.map { [$0.title: $0.tags.count] } == [["A": 2], ["B": 0], ["C": 0]])
    }

    @Test func aQueryTakesWildcardsSuggestingNothingForThemAndMarkingThoseThatFitNoTag() throws {
        let model = try openModelWithoutFilters()
        model.add(title: "t", tags: ["work-backlog"])
        #expect(TasksModel.allowedQueryText("@*Backlog") == "@*backlog")
        #expect(model.suggestQueryTags("@*back").isEmpty)
        #expect(model.checkQuery("@*backlog | @*nope*").unknown == ["*nope*"])
        model.addFilter(title: "Backlogs", query: "@*backlog")
        #expect(model.filters[0].matches == 1)
    }

    @Test func aFilterOpenOnTopOfTheFiltersListIsTheNavigationPathAndGoingBackLeavesIt() throws {
        let model = try openModelWithoutFilters()
        model.addFilter(title: "A", query: "@a")
        let id = model.filters[0].id
        model.list = .filters
        #expect(model.openFilterPath.isEmpty)
        model.openFilterPath = [id]
        #expect(model.list == .filter(id))
        #expect(model.openFilterPath == [id])
        model.openFilterPath = []
        #expect(model.list == .filters)
    }

    @Test func aSavedNewFilterIsShownAtTheEndOfTheOrder() throws {
        let model = try openModelWithoutFilters()
        model.addFilter(title: "A", query: "@a")
        model.list = .filters
        model.newFilter()
        #expect(model.filterRequest != nil)
        #expect(model.addFilter(title: "B", query: "@b"))
        #expect(model.filters.map(\.title) == ["A", "B"])
        #expect(model.list == .filter(model.filters[1].id))
        #expect(model.openFilterPath == [model.filters[1].id])
    }

    @Test func aRefusedNewFilterIsNotShown() throws {
        let model = try openModelWithoutFilters()
        #expect(!model.addFilter(title: "", query: "@a"))
        #expect(model.list == .filters)
    }

    @Test func eachDeviceOpensTheLastListElseTheFiltersList() throws {
        let defaults = UserDefaults.isolated()
        let store = try TaskStore.withFilters(root: root.appending(path: "Tasks").path)
        let first = TasksModel(store: store, defaults: defaults)
        #expect(first.list == .filters, "no last list")
        first.addFilter(title: "A", query: "@a")
        let id = first.filters.last!.id
        for list in [TasksList.filter(id), .filters] {
            first.list = list
            #expect(TasksModel(store: store, defaults: defaults).list == list)
        }
        first.list = .filter(id)
        // Deleted on another Device, while this one was closed.
        TasksModel(store: store).deleteFilter(id)
        #expect(TasksModel(store: store, defaults: defaults).list == .filters)
        // A list an older version stored is gone.
        defaults.set("backlog", forKey: "lastTasksList")
        #expect(TasksModel(store: store, defaults: defaults).list == .filters)
    }

    @Test func aFilterShownThatSyncDeletesShowsTheFiltersList() throws {
        let model = try openModelWithoutFilters()
        model.addFilter(title: "A", query: "@a")
        let id = model.filters[0].id
        model.list = .filter(id)
        try openModelWithoutFilters().deleteFilter(id)
        model.syncDidChange()
        #expect(model.list == .filters)
    }

    @Test func aFilterKeepsNamingATagAfterItIsDeleted() throws {
        let model = try openModelWithoutFilters()
        model.add(title: "t", tags: ["x"])
        model.addFilter(title: "F", query: "!@x")
        model.deleteTag("x")
        #expect(model.filters[0].query == "!@x")
        #expect(model.checkQuery("!@x").unknown == ["x"])
    }

    @Test func aFilterIsCreatedAtTheEndOfTheListAndShowsTheOpenTasksItsQueryMatches() throws {
        let model = try openModelWithoutFilters()
        model.add(title: "Reply", tags: ["work"])
        model.add(title: "Review", tags: ["work", "in-review"])
        model.add(title: "Milk", tags: ["home"])
        model.add(title: "Plan", tags: ["work"])
        #expect(model.filters.isEmpty)

        #expect(model.addFilter(title: "Work", query: "@work & !@in-review"))
        #expect(model.addFilter(title: "Home", query: "@home"))
        #expect(model.filters.map(\.title) == ["Work", "Home"])

        model.list = .filter(model.filters[0].id)
        #expect(model.tasks.map(\.title) == ["Reply", "Plan"])
        model.list = .filter(model.filters[1].id)
        #expect(model.tasks.map(\.title) == ["Milk"])
        model.list = .filters
        #expect(model.tasks.isEmpty)
    }

    @Test func aFilterWithoutTitleOrWithAnUnreadableQueryIsRefused() throws {
        let model = try openModelWithoutFilters()
        #expect(!model.addFilter(title: "  ", query: "@work"))
        #expect(!model.addFilter(title: "Work", query: "@work &"))
        #expect(model.filters.isEmpty)
        #expect(model.checkQuery("@work &").problem?.position == 7)
        #expect(model.checkQuery("@work").problem == nil)
    }

    @Test func aTaskLeavesAFilterAsSoonAsItNoLongerMatches() throws {
        let model = try openModelWithoutFilters()
        model.add(title: "Reply", tags: ["work"])
        model.addFilter(title: "Work", query: "@work")
        model.list = .filter(model.filters[0].id)
        #expect(model.tasks.map(\.title) == ["Reply"])

        model.deleteTag("work")
        #expect(model.tasks.isEmpty)
    }

    @Test func addingFromAFilterWithItsTagsStaysInItAndShowsInTheFiltersThatMatch() throws {
        let model = try openModelWithoutFilters()
        model.addFilter(title: "Work", query: "@work")
        let filter = TasksList.filter(model.filters[0].id)
        model.list = filter

        model.add(title: "Reply", tags: model.newQuickAdd().tags())
        #expect(model.list == filter)
        #expect(model.tasks.map(\.title) == ["Reply"])
        model.addFilter(title: "All", query: "*")
        model.list = .filter(model.filters[1].id)
        #expect(model.tasks.map(\.title) == ["Reply"])
    }

    @Test func aTaskIsDraggedInAFilterWithoutChangingOtherFilters() throws {
        let model = try openModelWithoutFilters()
        for title in ["one", "two", "three"] { model.add(title: title, tags: ["work"]) }
        model.addFilter(title: "Work", query: "@work")
        model.addFilter(title: "Other", query: "@work")
        model.list = .filter(model.filters[0].id)

        model.move(model.tasks[2].id, before: model.tasks[0].id)
        #expect(model.tasks.map(\.title) == ["three", "one", "two"])
        model.list = .filter(model.filters[1].id)
        #expect(model.tasks.map(\.title) == ["one", "two", "three"])
    }

    @Test func theSortMenuStateFollowsTheFilterShownAndSortsItsTasks() throws {
        let model = try openModelWithoutFilters()
        for (title, priority) in [("low", 4), ("high", 1), ("mid", 2)] as [(String, UInt8)] {
            model.add(title: title, priority: priority, tags: ["work"])
        }
        model.addFilter(title: "Work", query: "@work")
        model.list = .filters
        #expect(model.sort == nil)  // the Filters list has none
        model.list = .filter(model.filters[0].id)
        #expect(model.sort == .manual)
        #expect(model.tasks.map(\.title) == ["low", "high", "mid"])

        model.setSort(.priority(.ascending))
        #expect(model.sort == .priority(.ascending))
        #expect(model.tasks.map(\.title) == ["high", "mid", "low"])
        model.setSort(.priority(.descending))
        #expect(model.tasks.map(\.title) == ["low", "mid", "high"])

        // A drag across Priorities turns the Filter Manual, keeping what is shown.
        model.move(model.tasks[2].id, before: model.tasks[0].id)
        #expect(model.sort == .manual)
        #expect(model.tasks.map(\.title) == ["high", "low", "mid"])
    }

    @Test func aPriorityIsSetKeepingTheOtherFields() throws {
        let model = try openModel()
        model.add(title: "t", description: "d", priority: 3, tags: ["work"])
        let task = model.tasks[0]
        model.setPriority(task, to: 1)
        let saved = try #require(model.task(id: task.id))
        #expect((saved.priority, saved.title, saved.description) == (1, "t", "d"))
        #expect(saved.tags.map(\.name) == ["work"])
    }

    @Test func aPriorityIsNotWrittenWhenItIsTheOneSaved() async throws {
        let model = try openModel()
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
        model.setPriority(model.tasks[0], to: 3)
        #expect(stamps() == before)
    }

    @Test func aTaskMovesInASortedFilterWhenItsPriorityChanges() throws {
        let model = try openModelWithoutFilters()
        for (title, priority) in [("low", 3), ("high", 1)] as [(String, UInt8)] {
            model.add(title: title, priority: priority, tags: ["work"])
        }
        model.addFilter(title: "Work", query: "@work")
        model.list = .filter(model.filters[0].id)
        model.setSort(.priority(.ascending))
        #expect(model.tasks.map(\.title) == ["high", "low"])
        model.setPriority(model.tasks[0], to: 4)
        #expect(model.tasks.map(\.title) == ["low", "high"])
    }

    @Test func aSubtasksPriorityChangesWhileItsParentsFormIsOpen() throws {
        let model = try openModel()
        model.add(title: "p")
        let parent = model.tasks[0]
        model.addSubtask(title: "s", priority: 4, under: parent)
        model.startEditing(parent)
        model.edit(parent, title: " ", description: "", priority: 4, tags: [], due: nil)  // blocks leaving
        model.setPriority(model.subtasks(of: parent.id)[0], to: 1)
        #expect(model.subtasks(of: parent.id)[0].priority == 1)
        #expect(model.editing == [parent.id])
        #expect(model.isLeavingBlocked)
    }

    @Test func aTagIsAddedAndRemovedWithoutTouchingTheRest() throws {
        let model = try openModel()
        model.add(title: "t", description: "d", priority: 2, tags: ["work"])
        let task = model.tasks[0]
        #expect(model.toggleTag(task, "home"))
        var saved = try #require(model.task(id: task.id))
        #expect(Set(saved.tags.map(\.name)) == ["work", "home"])
        #expect((saved.priority, saved.title, saved.description) == (2, "t", "d"))
        #expect(model.toggleTag(task, "work"))  // `task` is stale: it is toggled as saved now
        saved = try #require(model.task(id: task.id))
        #expect(saved.tags.map(\.name) == ["home"])
    }

    @Test func aNewTagBecomesKnownAndAnInvalidOneIsRefused() throws {
        let model = try openModel()
        model.add(title: "t")
        #expect(!model.toggleTag(model.tasks[0], "No Good"))
        #expect(model.tasks[0].tags.isEmpty)
        #expect(model.toggleTag(model.tasks[0], "fresh"))
        #expect(model.allTags.map(\.name).contains("fresh"))
    }

    @Test func aTaskLeavesAFilterWhenItsTagIsRemoved() throws {
        let model = try openModelWithoutFilters()
        model.add(title: "t", tags: ["work"])
        model.addFilter(title: "Work", query: "@work")
        model.list = .filter(model.filters[0].id)
        model.toggleTag(model.tasks[0], "work")
        #expect(model.tasks.isEmpty)
    }

    @Test func aTaskChangesGroupWhenItsTagIsToggled() throws {
        let model = try openModelWithoutFilters()
        model.add(title: "t", tags: ["work"])
        model.add(title: "other", tags: ["work", "b"])  // makes "b" known
        #expect(model.addFilter(title: "Work", query: "@work", groupBy: "b"))
        model.list = .filter(model.filters[0].id)
        let t = try #require(model.tasks.first { $0.title == "t" })
        #expect(model.groups.first { $0.tag == "b" }?.tasks.map(\.title) == ["other"])
        model.toggleTag(t, "b")
        #expect(Set(model.groups.first { $0.tag == "b" }?.tasks.map(\.title) ?? []) == ["t", "other"])
    }

    @Test func aSubtasksTagChangesWhileItsParentsFormIsOpen() throws {
        let model = try openModel()
        model.add(title: "p")
        let parent = model.tasks[0]
        model.addSubtask(title: "s", under: parent)
        model.startEditing(parent)
        model.edit(parent, title: " ", description: "", priority: 4, tags: [], due: nil)  // blocks leaving
        model.toggleTag(model.subtasks(of: parent.id)[0], "work")
        #expect(model.subtasks(of: parent.id)[0].tags.map(\.name) == ["work"])
        #expect(model.editing == [parent.id])
        #expect(model.isLeavingBlocked)
    }

    @Test func theSortKeysComeFromTheCore() {
        #expect(sortKeys() == [.manual, .priority, .due])
        #expect(sortWithKey(sort: .manual, key: .priority) == .priority(.ascending))
        #expect(sortWithKey(sort: .priority(.descending), key: .priority) == .priority(.descending))
    }

    @Test func aTaskThatLeavesAFilterAndComesBackStartsAtTheEnd() throws {
        let model = try openModelWithoutFilters()
        for title in ["one", "two", "three"] { model.add(title: title, tags: ["work"]) }
        model.addFilter(title: "Work", query: "@work")
        model.addFilter(title: "All", query: "*")
        let filter = TasksList.filter(model.filters[0].id)
        model.list = filter
        model.move(model.tasks[2].id, before: model.tasks[0].id)
        let moved = model.tasks[0]

        model.list = .filter(model.filters[1].id)
        model.edit(
            moved, title: moved.title, description: moved.description, priority: moved.priority, tags: [], due: nil)
        // Any write of the Filter's file drops the places of Tasks it no longer shows.
        model.editFilter(model.filters[0].id, title: "Work", query: "@work", groupBy: "")
        let away = model.tasks.first { $0.id == moved.id }!
        model.edit(
            away, title: away.title, description: away.description, priority: away.priority, tags: ["work"], due: nil)
        model.list = filter
        #expect(model.tasks.map(\.title) == ["one", "two", "three"])
    }

    @Test func aFilterIsEditedKeepingItsPlaceAndRefusingWhatCreatingRefuses() throws {
        let model = try openModelWithoutFilters()
        model.addFilter(title: "Work", query: "@work")
        model.addFilter(title: "Home", query: "@home")
        let id = model.filters[0].id

        #expect(model.editFilter(id, title: "Office", query: "@office", groupBy: ""))
        #expect(model.filters.map(\.title) == ["Office", "Home"])
        #expect(model.filters[0].query == "@office")
        #expect(!model.editFilter(id, title: " ", query: "@office", groupBy: ""))
        #expect(!model.editFilter(id, title: "Office", query: "@office |", groupBy: ""))
        #expect(model.filters[0].query == "@office")
    }

    @Test func aGroupedFilterShowsItsGroupsAndAGroupTakesItsOwnDrags() throws {
        let store = try TaskStore.open(root: root.appending(path: "Tasks").path)
        let model = TasksModel(store: store)
        _ = try store.create(title: "plain", priority: 4, tags: [])
        _ = try store.create(title: "both", priority: 4, tags: ["a", "b"])
        _ = try store.create(title: "other", priority: 4, tags: ["c"])
        #expect(model.checkGroupBy("@a @nope") != nil)
        #expect(model.checkGroupBy("@a @b") == nil)
        #expect(!model.addFilter(title: "G", query: "!@c", groupBy: "@a @nope"))
        #expect(model.addFilter(title: "G", query: "!@c", groupBy: "@b @a @c"))
        model.list = .filter(model.filters[0].id)

        #expect(model.groups.map(\.tag) == [nil, "b", "a", "c"])
        #expect(model.groups.map { $0.tasks.map(\.title) } == [["plain"], ["both"], ["both"], []])
        #expect(model.isGrouped)

        #expect(model.editFilter(model.filters[0].id, title: "G", query: "!@c", groupBy: ""))
        #expect(!model.isGrouped)
        #expect(model.tasks.map(\.title) == ["plain", "both"])
    }

    @Test func deletingATagTakesItOutOfEveryGroupByAndItsHeadingGoes() throws {
        let store = try TaskStore.open(root: root.appending(path: "Tasks").path)
        let model = TasksModel(store: store)
        _ = try store.create(title: "t", priority: 4, tags: ["a", "b"])
        #expect(model.addFilter(title: "G", query: "*", groupBy: "@a @b"))
        model.list = .filter(model.filters[0].id)
        #expect(model.groups.map(\.tag) == [nil, "a", "b"])

        model.deleteTag("a")
        #expect(model.filters[0].groupBy == ["b"])
        #expect(model.groups.map(\.tag) == [nil, "b"])
    }

    @Test func theGroupByFieldSuggestsTagsNotYetListed() throws {
        let model = try openModel()
        model.add(title: "t", tags: ["work", "wine", "home"])
        #expect(model.suggestGroupByTags("@work @w") == ["wine"])
        #expect(model.suggestGroupByTags("@w") == ["wine", "work"])
        #expect(model.suggestGroupByTags("@work ").isEmpty)
        #expect(TasksModel.completingQuery("@work @w", with: "wine") == "@work @wine")
    }

    @Test func aDragInOneGroupPassesItsGroupAndLeavesTheOthers() throws {
        let store = try TaskStore.open(root: root.appending(path: "Tasks").path)
        let model = TasksModel(store: store)
        for title in ["p", "q"] { _ = try store.create(title: title, priority: 4, tags: []) }
        for title in ["x", "y"] { _ = try store.create(title: title, priority: 4, tags: ["a", "b"]) }
        #expect(model.addFilter(title: "G", query: "*", groupBy: "@a @b"))
        model.list = .filter(model.filters[0].id)

        let (p, q) = (model.groups[0].tasks[0].id, model.groups[0].tasks[1].id)
        let (x, y) = (model.groups[1].tasks[0].id, model.groups[1].tasks[1].id)
        model.move(y, before: x, in: "a")
        #expect(model.groups.map { $0.tasks.map(\.title) } == [["p", "q"], ["y", "x"], ["x", "y"]])
        model.move(p, before: nil, in: nil)
        #expect(model.groups.map { $0.tasks.map(\.title) } == [["q", "p"], ["y", "x"], ["x", "y"]])
        model.move(p, before: q, in: "c")  // no such Group
        #expect(model.groups.map { $0.tasks.map(\.title) } == [["q", "p"], ["y", "x"], ["x", "y"]])
    }

    @Test func deletingAFilterLeavesTheTasksAndLeavesItsOpenList() throws {
        let model = try openModelWithoutFilters()
        model.add(title: "Reply", tags: ["work"])
        model.addFilter(title: "Work", query: "@work")
        model.addFilter(title: "Home", query: "@home")
        let id = model.filters[0].id
        model.list = .filter(id)
        let task = model.tasks[0]

        model.deleteFilter(id)
        #expect(model.filters.map(\.title) == ["Home"])
        #expect(model.list == .filters)
        #expect(model.task(id: task.id)?.title == "Reply")
    }

    @Test func aFilterOnDueDatesCountsAndListsWhatIsDueTodayOrUndated() throws {
        let model = try openModelWithoutFilters()
        let today = Due(moment: .now, withTime: false)
        let tomorrow = Due(moment: Calendar.current.date(byAdding: .day, value: 1, to: .now)!, withTime: false)
        model.add(title: "undated")
        model.add(title: "today", due: today)
        model.add(title: "tomorrow", due: tomorrow)
        model.add(title: "parked", tags: ["backlog"])
        #expect(model.addFilter(title: "Today", query: "(due<=today | !due) & !@backlog"))
        #expect(model.filters.map(\.matches) == [2])
        model.list = .filter(model.filters[0].id)
        #expect(Set(model.tasks.map(\.title)) == ["undated", "today"])
        #expect(!model.addFilter(title: "Bad", query: "due<=soon"))
    }

    @Test func filtersAreReorderedAndCountTheirActiveTasks() throws {
        let model = try openModelWithoutFilters()
        model.add(title: "one", tags: ["a"])
        model.add(title: "two", tags: ["a"])
        model.addFilter(title: "A", query: "@a")
        model.addFilter(title: "B", query: "@b")
        model.addFilter(title: "C", query: "@c")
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
