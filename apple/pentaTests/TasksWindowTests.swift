import Foundation
import SwiftUI
import Testing

@testable import penta

@MainActor @Suite struct TasksWindowTests: TasksFolder {
    let root = FileManager.default.temporaryDirectory
        .appending(path: UUID().uuidString, directoryHint: .isDirectory)

    @Test func aDueShortcutIsCommittedFromTheEditSheetInOneWrite() throws {
        let (model, window) = try openModel()
        model.add(title: "Pay rent", due: june3)
        let quickAdd = TaskQuickAdd.fromTitle(title: "Pay rent")
        quickAdd.replace(start: 8, end: 8, with: " 2030-05-06 p1")
        let saved = try #require(
            window.commit(quickAdd, to: window.tasks[0], description: "", priority: 4, tags: [], due: june3))
        #expect(saved.due == Due(date: Day(year: 2030, month: 5, day: 6), time: nil))
        #expect(saved.priority == 1)
        #expect(saved.title == "Pay rent")
    }

    @Test func aVideoFileIsCopiedBesideTheTasksAndAnythingElseRefused() throws {
        let (model, window) = try openModel()
        let mp4 = try #require(window.addAttachment(file: fixture("small.mp4")))
        let mov = try #require(window.addAttachment(file: fixture("small.mov")))
        #expect(mp4.hasSuffix(".mp4") && mov.hasSuffix(".mov"))
        #expect(model.attachment(mp4) == (try Data(contentsOf: fixture("small.mp4"))))
        #expect(
            window.attachments.file(mp4).map {
                FileManager.default.contentsEqual(atPath: $0.path, andPath: fixture("small.mp4").path)
            } == true)
        #expect(window.attachments.file("aaaaaaaaaaaa.mp4") == nil)
        #expect(window.addAttachment(file: fixture("not-a-video.txt")) == nil)
        #expect(window.addAttachment(file: fixture("missing.mp4")) == nil)
        window.releaseAttachments()
        #expect(!fileExists(mp4) && !fileExists(mov))
    }

    @Test func anImageRemovedFromTheDescriptionIsDeletedOnRelease() throws {
        let (model, window) = try openModel()
        let started = try #require(window.addAttachment(png))
        #expect(model.add(title: "a", description: "![](\(started))"))
        window.startEditing(window.tasks[0])
        let added = try #require(window.addAttachment(png))
        window.edit(window.tasks[0], title: "a", description: "![](\(added))", priority: 4, tags: [], due: nil)
        window.edit(window.tasks[0], title: "a", description: "", priority: 4, tags: [], due: nil)
        window.releaseAttachments()
        #expect(!fileExists(started))
        #expect(!fileExists(added))
    }

    @Test func anImageStillShownSurvivesRelease() throws {
        let (model, window) = try openModel()
        let image = try #require(window.addAttachment(png))
        #expect(model.add(title: "a", description: "![](\(image))"))
        window.startEditing(window.tasks[0])
        window.releaseAttachments()
        #expect(fileExists(image))
    }

    @Test func imagesPastedIntoANewTaskAreDeletedOnCancel() throws {
        let (_, window) = try openModel()
        let image = try #require(window.addAttachment(png))
        window.releaseAttachments()
        #expect(!fileExists(image))
    }

    @Test func aTaskAddedKeepsItsImagesAndLosesTheOnesRemovedAgain() throws {
        let (model, window) = try openModel()
        let shown = try #require(window.addAttachment(png))
        let removed = try #require(window.addAttachment(png))
        #expect(model.add(title: "a", description: "![](\(shown))"))
        window.releaseAttachments()
        #expect(fileExists(shown))
        #expect(!fileExists(removed))
    }

    @Test func aNewTaskInAFilterStartsWithItsRequiredTagsAsShortcuts() throws {
        let (model, window) = try openModel()
        window.addFilter(title: "Zeta", query: "@backlog")
        window.list = .filter(model.filters.first { $0.title == "Zeta" }!.id)
        let quickAdd = window.newQuickAdd()
        #expect(quickAdd.text() == "@backlog ")
        #expect(quickAdd.tags() == ["backlog"])
        window.list = .filters
        #expect(window.newQuickAdd().text() == "")
    }

    @Test func markingDoneClosesTheTaskAndItsSubtasksAtOnceWithNothingToRevert() throws {
        let (model, window) = try openModel()
        model.add(title: "Parent")
        let parent = window.tasks[0]
        model.addSubtask(title: "Child", under: parent)
        window.startEditing(parent)
        #expect(window.open(id: window.subtasks(of: parent.id)[0].id))
        model.markDone(id: parent.id)
        #expect(window.tasks.isEmpty && model.pendingCloses.isEmpty && window.editing.isEmpty)
        #expect(try openModel().window.tasks.isEmpty)
        model.markDone(id: "gone")  // quiet
    }

    @Test func closingTheTaskOfTheSheetTakesItOffTheStack() throws {
        let (model, window) = try openModel()
        model.add(title: "a")
        model.addSubtask(title: "sub", under: window.tasks[0])
        window.startEditing(window.tasks[0])
        window.open(id: window.tasks[1].id)
        model.close(window.tasks[1], as: .done)
        #expect(window.editing == [window.tasks[0].id])
        model.close(window.tasks[0], as: .rejected)
        #expect(window.editing.isEmpty)
    }

    @Test func aCloseIsCommittedWhenItsToastGoesAway() async throws {
        let model = TasksModel(
            store: try TaskStore.withFilters(
                root: root.appending(path: "Tasks").path),
            revertWindow: .milliseconds(20))
        let window = TasksWindow(over: model)
        window.list = .filter(model.filters[0].id)
        model.add(title: "Gone")
        model.close(window.tasks[0], as: .rejected)
        try await Task.sleep(for: .milliseconds(300))
        #expect(model.pendingCloses.isEmpty)
        #expect(try openModel().window.tasks.isEmpty)
    }

    @Test func openingBlockersStacksTasksAndBackPopsThem() throws {
        let (model, window) = try openModel()
        model.add(title: "b")
        model.add(title: "a")
        let (a, b) = (window.tasks[1], window.tasks[0])
        model.setBlockedBy(a, to: [b.id])
        window.startEditing(window.tasks[1])
        #expect(window.open(id: window.tasks[1].blockedBy[0].id))
        #expect(window.editing == [a.id, b.id])
        window.back()
        #expect(window.editing == [a.id])
        window.closeEditing()
        #expect(window.editing.isEmpty)
    }

    @Test func aSubtaskOpensOnTopOfItsParentAndMixesWithBlockers() throws {
        let (model, window) = try openModel()
        model.add(title: "p")
        let p = window.tasks[0]
        model.addSubtask(title: "s", under: p)
        let s = window.subtasks(of: p.id)[0]
        window.startEditing(p)
        #expect(window.open(id: s.id))
        #expect(window.editing == [p.id, s.id])
        window.back()
        #expect(window.editing == [p.id])
    }

    @Test func aSubtasksParentOpensOnTopOrGoesBackWhenJustBelow() throws {
        let (model, window) = try openModel()
        model.add(title: "p")
        let p = window.tasks[0]
        model.addSubtask(title: "s", under: p)
        let s = window.subtasks(of: p.id)[0]
        window.startEditing(s)
        #expect(window.open(id: p.id))
        #expect(window.editing == [s.id, p.id])
        #expect(window.open(id: s.id))
        #expect(window.editing == [s.id])
    }

    @Test func subtasksAddedInARowKeepTheirOrder() throws {
        let (model, window) = try openModel()
        model.add(title: "p")
        let p = window.tasks[0]
        for title in ["one", "two", "three"] { model.addSubtask(title: title, under: p) }
        model.addSubtask(title: "nested", under: window.subtasks(of: p.id)[0])
        model.addSubtask(title: "four", under: p)
        #expect(window.subtasks(of: p.id).map(\.title) == ["one", "two", "three", "four"])
        #expect(window.editing.isEmpty)
    }

    @Test func aBlockerOutsideTheListShownOpensWithoutChangingTheListShown() throws {
        let (model, window) = try openModel()
        model.add(title: "far", tags: ["far"])
        model.add(title: "a")
        let farTask = window.tasks[0]
        window.addFilter(title: "Near", query: "!@far")
        let near = TasksList.filter(model.filters.last!.id)
        window.list = near
        model.setBlockedBy(window.tasks[0], to: [farTask.id])
        window.startEditing(window.tasks[0])
        #expect(window.open(id: window.tasks[0].blockedBy[0].id))
        #expect(window.editing.last == farTask.id)
        #expect(window.list == near)
    }

    @Test func aClosedBlockerAndAnEmptyTitleRefuseOpening() throws {
        let (model, window) = try openModel()
        model.add(title: "b")
        model.add(title: "a")
        let (a, b) = (window.tasks[1], window.tasks[0])
        model.setBlockedBy(a, to: [b.id])
        window.startEditing(a)
        window.edit(a, title: " ", description: "", priority: 4, tags: [], due: nil)
        #expect(!window.open(id: b.id))
        window.edit(a, title: "a", description: "", priority: 4, tags: [], due: nil)
        #expect(window.open(id: b.id))
        window.back()
        model.close(window.tasks[0], as: .rejected)
        model.commit()
        #expect(!window.open(id: b.id))
        #expect(window.editing == [a.id])
    }

    @Test func backIsRefusedWhileTheTitleOnTopIsEmptyAndShowsTheLatestSavedState() throws {
        let (model, window) = try openModel()
        model.add(title: "b")
        model.add(title: "a")
        let (a, b) = (window.tasks[1], window.tasks[0])
        model.setBlockedBy(a, to: [b.id])
        window.startEditing(a)
        window.open(id: window.tasks[1].blockedBy[0].id)
        window.edit(b, title: "", description: "", priority: 4, tags: [], due: nil)
        window.back()
        #expect(window.editing == [a.id, b.id])
        window.edit(b, title: "b2", description: "", priority: 4, tags: [], due: nil)
        window.back()
        #expect(window.task(id: a.id)?.blockedBy.map(\.title) == ["b2"])
    }

    @Test func committingQuickAddAppliesTheShortcutsAndLeavesThemOutOfTheTitle() throws {
        let (model, window) = try openModel()
        model.add(title: "Fix login", priority: 3, tags: ["home"])
        let quickAdd = TaskQuickAdd.fromTitle(title: "Fix login")
        quickAdd.replace(start: 9, end: 9, with: " p1 @bug")
        let saved = window.commit(quickAdd, to: window.tasks[0], description: "", priority: 3, tags: ["home"], due: nil)
        #expect(saved?.title == "Fix login")
        #expect(saved?.priority == 1)
        #expect(saved?.tags.map(\.name) == ["home", "bug"])
    }

    @Test func aSavedTitleStaysAsItIsWhenCommitted() throws {
        let (model, window) = try openModel()
        model.add(title: "Ship p1 @bug", priority: 3)
        let quickAdd = TaskQuickAdd.fromTitle(title: "Ship p1 @bug")
        let saved = window.commit(quickAdd, to: window.tasks[0], description: "", priority: 3, tags: [], due: nil)
        #expect(saved?.title == "Ship p1 @bug")
        #expect(saved?.priority == 3)
        #expect(saved?.tags.isEmpty == true)
    }

    @Test func thePickerOverridesAPendingPriorityShortcutButALaterOneWins() throws {
        let (model, window) = try openModel()
        model.add(title: "Fix", priority: 4)
        let quickAdd = TaskQuickAdd.fromTitle(title: "Fix")
        quickAdd.replace(start: 3, end: 3, with: " p1")
        quickAdd.ignorePriority()  // the picker was used
        var saved = window.commit(quickAdd, to: window.tasks[0], description: "", priority: 3, tags: [], due: nil)
        #expect(saved?.title == "Fix p1")
        #expect(saved?.priority == 3)
        quickAdd.replace(start: 6, end: 6, with: " p2 ")
        saved = window.commit(quickAdd, to: window.tasks[0], description: "", priority: 3, tags: [], due: nil)
        #expect(saved?.title == "Fix p1")
        #expect(saved?.priority == 2)
    }

    @Test func committingOnlyShortcutsChangesNothing() throws {
        let (model, window) = try openModel()
        model.add(title: "Fix", priority: 4)
        let quickAdd = TaskQuickAdd.fromTitle(title: "")
        quickAdd.replace(start: 0, end: 0, with: "p1 @bug ")
        #expect(window.commit(quickAdd, to: window.tasks[0], description: "", priority: 4, tags: [], due: nil) == nil)
        #expect(window.tasks[0].priority == 4)
    }

    @Test func aTaskIsDraggedBeforeAnotherAndToTheEnd() throws {
        let (model, window) = try openModel()
        for title in ["a", "b", "c"] { model.add(title: title) }
        window.move(window.tasks[2].id, before: window.tasks[0].id)
        #expect(window.tasks.map(\.title) == ["c", "a", "b"])
        window.move(window.tasks[0].id, before: nil)
        #expect(window.tasks.map(\.title) == ["a", "b", "c"])
        #expect(try openModel().window.tasks.map(\.title) == ["a", "b", "c"])
    }

    @Test func aTaskDroppedOnARowOfItsGroupMovesOrBecomesASubtask() throws {
        let (model, window) = try openModel()
        for title in ["a", "b", "c"] { model.add(title: title) }
        let (a, b, c) = (window.tasks[0].id, window.tasks[1].id, window.tasks[2].id)
        window.drop(a, on: b, at: .after)
        #expect(window.tasks.map(\.title) == ["b", "a", "c"])
        window.drop(a, on: b, at: .before)
        #expect(window.tasks.map(\.title) == ["a", "b", "c"])
        window.drop(a, on: nil, at: .before)
        #expect(window.tasks.map(\.title) == ["b", "c", "a"])
        window.drop(c, on: b, at: .onto)
        #expect(window.tasks.map(\.title) == ["b", "c", "a"])
        #expect(window.tasks[1].parent == b)
        window.drop(b, on: c, at: .onto)  // not onto its own Subtask
        #expect(window.tasks[0].parent == nil)
    }

    @Test func aTaskDroppedOntoAnotherBecomesItsSubtaskJustBelowIt() throws {
        let (model, window) = try openModel()
        for title in ["a", "b", "c"] { model.add(title: title, tags: ["x"]) }
        window.dropOnto(window.tasks[2], parent: window.tasks[0])
        #expect(window.tasks.map(\.title) == ["a", "c", "b"])
        #expect(window.tasks[1].parentTitle == "a")
        #expect(window.tasks[1].tags.map(\.name) == ["x"])
        // Not onto one of its own Subtasks.
        window.dropOnto(window.tasks[0], parent: window.tasks[1])
        #expect(window.tasks[0].parent == nil)
    }

    @Test func aSubtaskIsDraggedAboveItsParentAndKeepsIt() throws {
        let (model, window) = try openModel()
        model.add(title: "a")
        model.addSubtask(title: "b", under: window.tasks[0])
        let parent = window.tasks[0].id
        window.move(window.tasks[1].id, before: window.tasks[0].id)
        #expect(window.tasks.map(\.title) == ["b", "a"])
        #expect(window.tasks.map(\.parent) == [parent, nil])
    }

    @Test func aSubtaskDraggedPastASiblingInAFilterChangesTheSheetOrder() throws {
        let (model, window) = try openModel()
        model.add(title: "p")
        let p = window.tasks[0]
        for title in ["x", "y"] { model.addSubtask(title: title, under: p) }
        #expect(window.tasks.map(\.title) == ["p", "x", "y"])
        window.move(window.tasks[2].id, before: window.tasks[1].id)
        #expect(window.tasks.map(\.title) == ["p", "y", "x"])
        #expect(window.subtasks(of: p.id).map(\.title) == ["y", "x"])
    }

    @Test func aTaskAddedInAFilterGetsTheTagsItsQueryRequires() throws {
        let (model, window) = try openModelWithoutFilters()
        window.addFilter(title: "Work", query: "@work & !@review")
        window.addFilter(title: "Either", query: "@a | @b")
        window.addFilter(title: "All", query: "*")
        let ids = model.filters.map(\.id)
        window.list = .filter(ids[0])
        #expect(model.add(title: "A", tags: ["x", "work"]))
        #expect(window.tasks.map { $0.tags.map(\.name).sorted() } == [["work", "x"]])
        window.list = .filter(ids[1])
        model.add(title: "B")
        window.list = .filter(ids[2])
        model.add(title: "C")
        #expect(window.tasks.map { [$0.title: $0.tags.count] } == [["A": 2], ["B": 0], ["C": 0]])
    }

    @Test func aFilterOpenOnTopOfTheFiltersListIsTheNavigationPathAndGoingBackLeavesIt() throws {
        let (model, window) = try openModelWithoutFilters()
        window.addFilter(title: "A", query: "@a")
        let id = model.filters[0].id
        window.list = .filters
        #expect(window.openFilterPath.isEmpty)
        window.openFilterPath = [id]
        #expect(window.list == .filter(id))
        #expect(window.openFilterPath == [id])
        window.openFilterPath = []
        #expect(window.list == .filters)
    }

    @Test func aSavedNewFilterIsShownAtTheEndOfTheOrder() throws {
        let (model, window) = try openModelWithoutFilters()
        window.addFilter(title: "A", query: "@a")
        window.list = .filters
        window.newFilter()
        #expect(window.filterRequest != nil)
        #expect(window.addFilter(title: "B", query: "@b"))
        #expect(model.filters.map(\.title) == ["A", "B"])
        #expect(window.list == .filter(model.filters[1].id))
        #expect(window.openFilterPath == [model.filters[1].id])
    }

    @Test func aRefusedNewFilterIsNotShown() throws {
        let (_, window) = try openModelWithoutFilters()
        #expect(!window.addFilter(title: "", query: "@a"))
        #expect(window.list == .filters)
    }

    @Test func aFilterShownThatSyncDeletesShowsTheFiltersList() throws {
        let (model, window) = try openModelWithoutFilters()
        window.addFilter(title: "A", query: "@a")
        let id = model.filters[0].id
        window.list = .filter(id)
        try openModelWithoutFilters().model.deleteFilter(id)
        model.syncDidChange()
        #expect(window.list == .filters)
    }

    @Test func aFilterIsCreatedAtTheEndOfTheListAndShowsTheOpenTasksItsQueryMatches() throws {
        let (model, window) = try openModelWithoutFilters()
        model.add(title: "Reply", tags: ["work"])
        model.add(title: "Review", tags: ["work", "in-review"])
        model.add(title: "Milk", tags: ["home"])
        model.add(title: "Plan", tags: ["work"])
        #expect(model.filters.isEmpty)

        #expect(window.addFilter(title: "Work", query: "@work & !@in-review"))
        #expect(window.addFilter(title: "Home", query: "@home"))
        #expect(model.filters.map(\.title) == ["Work", "Home"])

        window.list = .filter(model.filters[0].id)
        #expect(window.tasks.map(\.title) == ["Reply", "Plan"])
        window.list = .filter(model.filters[1].id)
        #expect(window.tasks.map(\.title) == ["Milk"])
        window.list = .filters
        #expect(window.tasks.isEmpty)
    }

    @Test func aTaskLeavesAFilterAsSoonAsItNoLongerMatches() throws {
        let (model, window) = try openModelWithoutFilters()
        model.add(title: "Reply", tags: ["work"])
        window.addFilter(title: "Work", query: "@work")
        window.list = .filter(model.filters[0].id)
        #expect(window.tasks.map(\.title) == ["Reply"])

        model.deleteTag("work")
        #expect(window.tasks.isEmpty)
    }

    @Test func addingFromAFilterWithItsTagsStaysInItAndShowsInTheFiltersThatMatch() throws {
        let (model, window) = try openModelWithoutFilters()
        window.addFilter(title: "Work", query: "@work")
        let filter = TasksList.filter(model.filters[0].id)
        window.list = filter

        model.add(title: "Reply", tags: window.newQuickAdd().tags())
        #expect(window.list == filter)
        #expect(window.tasks.map(\.title) == ["Reply"])
        window.addFilter(title: "All", query: "*")
        window.list = .filter(model.filters[1].id)
        #expect(window.tasks.map(\.title) == ["Reply"])
    }

    @Test func aTaskIsDraggedInAFilterWithoutChangingOtherFilters() throws {
        let (model, window) = try openModelWithoutFilters()
        for title in ["one", "two", "three"] { model.add(title: title, tags: ["work"]) }
        window.addFilter(title: "Work", query: "@work")
        window.addFilter(title: "Other", query: "@work")
        window.list = .filter(model.filters[0].id)

        window.move(window.tasks[2].id, before: window.tasks[0].id)
        #expect(window.tasks.map(\.title) == ["three", "one", "two"])
        window.list = .filter(model.filters[1].id)
        #expect(window.tasks.map(\.title) == ["one", "two", "three"])
    }

    @Test func theSortMenuStateFollowsTheFilterShownAndSortsItsTasks() throws {
        let (model, window) = try openModelWithoutFilters()
        for (title, priority) in [("low", 4), ("high", 1), ("mid", 2)] as [(String, UInt8)] {
            model.add(title: title, priority: priority, tags: ["work"])
        }
        window.addFilter(title: "Work", query: "@work")
        window.list = .filters
        #expect(window.sort == nil)  // the Filters list has none
        window.list = .filter(model.filters[0].id)
        #expect(window.sort == .manual)
        #expect(window.tasks.map(\.title) == ["low", "high", "mid"])

        window.setSort(.priority(.ascending))
        #expect(window.sort == .priority(.ascending))
        #expect(window.tasks.map(\.title) == ["high", "mid", "low"])
        window.setSort(.priority(.descending))
        #expect(window.tasks.map(\.title) == ["low", "mid", "high"])

        // A drag across Priorities turns the Filter Manual, keeping what is shown.
        window.move(window.tasks[2].id, before: window.tasks[0].id)
        #expect(window.sort == .manual)
        #expect(window.tasks.map(\.title) == ["high", "low", "mid"])
    }

    @Test func aTaskMovesInASortedFilterWhenItsPriorityChanges() throws {
        let (model, window) = try openModelWithoutFilters()
        for (title, priority) in [("low", 3), ("high", 1)] as [(String, UInt8)] {
            model.add(title: title, priority: priority, tags: ["work"])
        }
        window.addFilter(title: "Work", query: "@work")
        window.list = .filter(model.filters[0].id)
        window.setSort(.priority(.ascending))
        #expect(window.tasks.map(\.title) == ["high", "low"])
        model.setPriority(window.tasks[0], to: 4)
        #expect(window.tasks.map(\.title) == ["low", "high"])
    }

    @Test func aSubtasksPriorityChangesWhileItsParentsFormIsOpen() throws {
        let (model, window) = try openModel()
        model.add(title: "p")
        let parent = window.tasks[0]
        model.addSubtask(title: "s", priority: 4, under: parent)
        window.startEditing(parent)
        window.edit(parent, title: " ", description: "", priority: 4, tags: [], due: nil)  // blocks leaving
        model.setPriority(window.subtasks(of: parent.id)[0], to: 1)
        #expect(window.subtasks(of: parent.id)[0].priority == 1)
        #expect(window.editing == [parent.id])
        #expect(window.isLeavingBlocked)
    }

    @Test func aTaskLeavesAFilterWhenItsTagIsRemoved() throws {
        let (model, window) = try openModelWithoutFilters()
        model.add(title: "t", tags: ["work"])
        window.addFilter(title: "Work", query: "@work")
        window.list = .filter(model.filters[0].id)
        model.toggleTag(window.tasks[0], "work")
        #expect(window.tasks.isEmpty)
    }

    @Test func aTaskChangesGroupWhenItsTagIsToggled() throws {
        let (model, window) = try openModelWithoutFilters()
        model.add(title: "t", tags: ["work"])
        model.add(title: "other", tags: ["work", "b"])  // makes "b" known
        #expect(window.addFilter(title: "Work", query: "@work", groupBy: "b"))
        window.list = .filter(model.filters[0].id)
        let t = try #require(window.tasks.first { $0.title == "t" })
        #expect(window.groups.first { $0.tag == "b" }?.tasks.map(\.title) == ["other"])
        model.toggleTag(t, "b")
        #expect(Set(window.groups.first { $0.tag == "b" }?.tasks.map(\.title) ?? []) == ["t", "other"])
    }

    @Test func aSubtasksTagChangesWhileItsParentsFormIsOpen() throws {
        let (model, window) = try openModel()
        model.add(title: "p")
        let parent = window.tasks[0]
        model.addSubtask(title: "s", under: parent)
        window.startEditing(parent)
        window.edit(parent, title: " ", description: "", priority: 4, tags: [], due: nil)  // blocks leaving
        model.toggleTag(window.subtasks(of: parent.id)[0], "work")
        #expect(window.subtasks(of: parent.id)[0].tags.map(\.name) == ["work"])
        #expect(window.editing == [parent.id])
        #expect(window.isLeavingBlocked)
    }

    @Test func aTaskThatLeavesAFilterAndComesBackStartsAtTheEnd() throws {
        let (model, window) = try openModelWithoutFilters()
        for title in ["one", "two", "three"] { model.add(title: title, tags: ["work"]) }
        window.addFilter(title: "Work", query: "@work")
        window.addFilter(title: "All", query: "*")
        let filter = TasksList.filter(model.filters[0].id)
        window.list = filter
        window.move(window.tasks[2].id, before: window.tasks[0].id)
        let moved = window.tasks[0]

        window.list = .filter(model.filters[1].id)
        window.edit(
            moved, title: moved.title, description: moved.description, priority: moved.priority, tags: [], due: nil)
        // Any write of the Filter's file drops the places of Tasks it no longer shows.
        model.editFilter(model.filters[0].id, title: "Work", query: "@work", groupBy: "")
        let away = window.tasks.first { $0.id == moved.id }!
        window.edit(
            away, title: away.title, description: away.description, priority: away.priority, tags: ["work"], due: nil)
        window.list = filter
        #expect(window.tasks.map(\.title) == ["one", "two", "three"])
    }

    @Test func aGroupedFilterShowsItsGroupsAndAGroupTakesItsOwnDrags() throws {
        let store = try TaskStore.open(root: root.appending(path: "Tasks").path)
        let model = TasksModel(store: store)
        let window = TasksWindow(over: model)
        _ = try store.create(title: "plain", priority: 4, tags: [])
        _ = try store.create(title: "both", priority: 4, tags: ["a", "b"])
        _ = try store.create(title: "other", priority: 4, tags: ["c"])
        #expect(model.checkGroupBy("@a @nope") != nil)
        #expect(model.checkGroupBy("@a @b") == nil)
        #expect(!window.addFilter(title: "G", query: "!@c", groupBy: "@a @nope"))
        #expect(window.addFilter(title: "G", query: "!@c", groupBy: "@b @a @c"))
        window.list = .filter(model.filters[0].id)

        #expect(window.groups.map(\.tag) == [nil, "b", "a", "c"])
        #expect(window.groups.map { $0.tasks.map(\.title) } == [["plain"], ["both"], ["both"], []])
        #expect(window.isGrouped)

        #expect(model.editFilter(model.filters[0].id, title: "G", query: "!@c", groupBy: ""))
        #expect(!window.isGrouped)
        #expect(window.tasks.map(\.title) == ["plain", "both"])
    }

    @Test func deletingATagTakesItOutOfEveryGroupByAndItsHeadingGoes() throws {
        let store = try TaskStore.open(root: root.appending(path: "Tasks").path)
        let model = TasksModel(store: store)
        let window = TasksWindow(over: model)
        _ = try store.create(title: "t", priority: 4, tags: ["a", "b"])
        #expect(window.addFilter(title: "G", query: "*", groupBy: "@a @b"))
        window.list = .filter(model.filters[0].id)
        #expect(window.groups.map(\.tag) == [nil, "a", "b"])

        model.deleteTag("a")
        #expect(model.filters[0].groupBy == ["b"])
        #expect(window.groups.map(\.tag) == [nil, "b"])
    }

    @Test func aDragInOneGroupPassesItsGroupAndLeavesTheOthers() throws {
        let store = try TaskStore.open(root: root.appending(path: "Tasks").path)
        let model = TasksModel(store: store)
        let window = TasksWindow(over: model)
        for title in ["p", "q"] { _ = try store.create(title: title, priority: 4, tags: []) }
        for title in ["x", "y"] { _ = try store.create(title: title, priority: 4, tags: ["a", "b"]) }
        #expect(window.addFilter(title: "G", query: "*", groupBy: "@a @b"))
        window.list = .filter(model.filters[0].id)

        let (p, q) = (window.groups[0].tasks[0].id, window.groups[0].tasks[1].id)
        let (x, y) = (window.groups[1].tasks[0].id, window.groups[1].tasks[1].id)
        window.move(y, before: x, in: "a")
        #expect(window.groups.map { $0.tasks.map(\.title) } == [["p", "q"], ["y", "x"], ["x", "y"]])
        window.move(p, before: nil, in: nil)
        #expect(window.groups.map { $0.tasks.map(\.title) } == [["q", "p"], ["y", "x"], ["x", "y"]])
        window.move(p, before: q, in: "c")  // no such Group
        #expect(window.groups.map { $0.tasks.map(\.title) } == [["q", "p"], ["y", "x"], ["x", "y"]])
    }

    @Test func deletingAFilterLeavesTheTasksAndLeavesItsOpenList() throws {
        let (model, window) = try openModelWithoutFilters()
        model.add(title: "Reply", tags: ["work"])
        window.addFilter(title: "Work", query: "@work")
        window.addFilter(title: "Home", query: "@home")
        let id = model.filters[0].id
        window.list = .filter(id)
        let task = window.tasks[0]

        model.deleteFilter(id)
        #expect(model.filters.map(\.title) == ["Home"])
        #expect(window.list == .filters)
        #expect(window.task(id: task.id)?.title == "Reply")
    }

    @Test func aFilterOnDueDatesCountsAndListsWhatIsDueTodayOrUndated() throws {
        let (model, window) = try openModelWithoutFilters()
        let today = Due(moment: .now, withTime: false)
        let tomorrow = Due(moment: Calendar.current.date(byAdding: .day, value: 1, to: .now)!, withTime: false)
        model.add(title: "undated")
        model.add(title: "today", due: today)
        model.add(title: "tomorrow", due: tomorrow)
        model.add(title: "parked", tags: ["backlog"])
        #expect(window.addFilter(title: "Today", query: "(due<=today | !due) & !@backlog"))
        #expect(model.filters.map(\.matches) == [2])
        window.list = .filter(model.filters[0].id)
        #expect(Set(window.tasks.map(\.title)) == ["undated", "today"])
        #expect(!window.addFilter(title: "Bad", query: "due<=soon"))
    }

    @Test func eachDeviceOpensTheLastListElseTheFiltersList() throws {
        let defaults = UserDefaults.isolated()
        let model = TasksModel(store: try TaskStore.withFilters(root: root.appending(path: "Tasks").path))
        let first = TasksWindow(over: model, remembering: defaults)
        #expect(first.list == .filters, "no last list")
        first.addFilter(title: "A", query: "@a")
        let id = model.filters.last!.id
        for list in [TasksList.filter(id), .filters] {
            first.list = list
            #expect(TasksWindow(over: model, remembering: defaults).list == list)
        }
        first.list = .filter(id)
        // Deleted on another Device, while this one was closed.
        model.deleteFilter(id)
        #expect(TasksWindow(over: model, remembering: defaults).list == .filters)
        // A list an older version stored is gone.
        defaults.set("backlog", forKey: "lastTasksList")
        #expect(TasksWindow(over: model, remembering: defaults).list == .filters)
    }

    @Test func twoWindowsKeepTheirOwnListAndTaskSheetOverOneModel() throws {
        let (model, first) = try openModel()
        let second = TasksWindow(over: model)
        let backlog = TasksList.filter(model.filters[2].id)
        model.add(title: "Shared")
        second.list = backlog
        first.startEditing(first.tasks[0])

        #expect(first.list == .filter(model.filters[0].id))
        #expect(second.list == backlog)
        #expect(first.editing == [first.tasks[0].id])
        #expect(second.editing.isEmpty)
        second.isAddingTask = true
        #expect(!first.isAddingTask)
        second.newFilter()
        #expect(first.filterRequest == nil)
    }

    @Test func aTaskAddedThroughOneWindowShowsInTheOthersList() throws {
        let (model, first) = try openModel()
        let second = TasksWindow(over: model)
        second.list = first.list

        #expect(model.add(title: "From the first"))

        #expect(first.tasks.map(\.title) == ["From the first"])
        #expect(second.tasks.map(\.title) == ["From the first"])
    }

    @Test func aTaskClosedInOneWindowLeavesTheSheetOfTheOther() throws {
        let (model, first) = try openModel()
        let second = TasksWindow(over: model)
        model.add(title: "Doomed")
        second.startEditing(first.tasks[0])

        model.close(first.tasks[0], as: .done)

        #expect(second.editing.isEmpty)
    }

    @Test func aFilterDeletedHereLeavesTheListOfEveryWindowShowingIt() throws {
        let (model, first) = try openModel()
        let second = TasksWindow(over: model)
        second.list = first.list

        model.deleteFilter(model.filters[0].id)

        #expect(first.list == .filters && second.list == .filters)
    }
}
