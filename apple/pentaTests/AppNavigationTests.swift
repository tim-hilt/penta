import Foundation
import Testing

@testable import penta

@MainActor @Suite struct AppNavigationTests {
    /// A Device's defaults, empty until the test fills them.
    private func device() -> UserDefaults {
        let name = "AppNavigationTests-\(UUID().uuidString)"
        let defaults = UserDefaults(suiteName: name)!
        defaults.removePersistentDomain(forName: name)
        return defaults
    }

    @Test func theContextsComeInTheFixedOrderWithTheirSymbols() {
        #expect(AppContext.allCases.map(\.rawValue) == ["tasks", "notes", "drawings", "bookmarks", "books"])
        #expect(
            AppContext.allCases.map(\.symbol) == [
                "checklist", "note.text", "scribble.variable", "bookmark", "books.vertical",
            ])
    }

    @Test func theFirstLaunchOpensOnTasks() {
        #expect(AppNavigation(remembering: device()).selected == .tasks)
    }

    @Test func aWindowsContextSwitchIsTheNextLaunchsContextAndLeavesAnotherWindowAlone() {
        let defaults = device()
        let first = AppNavigation(remembering: defaults)
        let second = AppNavigation(remembering: defaults)
        second.selected = .notes
        #expect(first.selected == .tasks)
        #expect(AppNavigation(remembering: defaults).selected == .notes)
    }

    @Test func aNewWindowShowsTheContextOfTheWindowInFrontNotTheOneSwitchedToLast() {
        let defaults = device()
        let front = AppNavigation(remembering: defaults)
        let behind = AppNavigation(remembering: defaults)
        front.selected = .books
        behind.selected = .notes
        front.rememberSelected()
        #expect(AppNavigation(remembering: defaults).selected == .books)
    }

    @Test func newFilterNeedsTheTasksContextWithNoItemOpen() {
        let navigation = AppNavigation(remembering: nil)
        #expect(navigation.canCreateFilter)
        navigation.isItemOpen = true
        #expect(!navigation.canCreateFilter)
        navigation.isItemOpen = false
        navigation.selected = .notes
        #expect(!navigation.canCreateFilter)
    }

    @Test func switchingSelectsTheContext() {
        let navigation = AppNavigation(remembering: device())
        navigation.selected = .books
        #expect(navigation.selected == .books)
    }

    @Test func theLastContextIsRestoredOnTheSameDevice() {
        let defaults = device()
        AppNavigation(remembering: defaults).selected = .bookmarks
        #expect(AppNavigation(remembering: defaults).selected == .bookmarks)
    }

    @Test func aDeviceThatRemembersNothingStartsOnTasks() {
        AppNavigation(remembering: nil).selected = .notes
        #expect(AppNavigation(remembering: nil).selected == .tasks)
    }

    @Test func anUnknownRememberedContextFallsBackToTasks() {
        let defaults = device()
        defaults.set("recipes", forKey: "lastContext")
        #expect(AppNavigation(remembering: defaults).selected == .tasks)
    }

    @Test func shortcutsAreCommandOneToFiveInOrder() {
        #expect(AppContext.allCases.map(\.shortcutDigit) == [1, 2, 3, 4, 5])
    }

    @Test func switchingIsAvailableUnlessAnItemIsOpen() {
        let navigation = AppNavigation(remembering: nil)
        #expect(navigation.canSwitchContext)
        navigation.isItemOpen = true
        #expect(!navigation.canSwitchContext)
        navigation.isItemOpen = false
        #expect(navigation.canSwitchContext)
    }

    @Test func settingsOpenOverTheContextWithoutChangingIt() {
        let navigation = AppNavigation(remembering: nil)
        navigation.selected = .books
        navigation.isShowingSettings = true
        #expect(navigation.selected == .books)
    }

    @Test func settingsAreNotRememberedAsTheLastContext() {
        let defaults = device()
        let navigation = AppNavigation(remembering: defaults)
        navigation.selected = .notes
        navigation.isShowingSettings = true
        #expect(AppNavigation(remembering: defaults).selected == .notes)
    }

    @Test func aLinkClosesSettingsAndSwitchesToTheContext() {
        let navigation = AppNavigation(remembering: nil)
        navigation.isShowingSettings = true
        _ = navigation.follow(URL(string: "penta://tasks")!)
        #expect(!navigation.isShowingSettings)
        #expect(navigation.selected == .tasks)
    }

    @Test func aContextLinkSwitchesToTheContext() {
        let navigation = AppNavigation(remembering: nil)
        #expect(navigation.follow(URL(string: "penta://books")!) == .init(context: .books, itemID: nil))
        #expect(navigation.selected == .books)
    }

    @Test func anItemLinkSwitchesToTheContextAndNamesTheItem() {
        let navigation = AppNavigation(remembering: nil)
        #expect(
            navigation.follow(URL(string: "penta://drawings/abc123")!) == .init(context: .drawings, itemID: "abc123"))
        #expect(navigation.selected == .drawings)
    }

    @Test func unknownContextsAndOtherURLsAreIgnored() {
        let navigation = AppNavigation(remembering: nil)
        #expect(navigation.follow(URL(string: "penta://recipes/1")!) == nil)
        #expect(navigation.follow(URL(string: "https://drawings/1")!) == nil)
        #expect(navigation.selected == .tasks)
    }
}

// MARK: Links

extension AppNavigationTests {
    /// A window's link handling over a temporary Drawings folder and Library.
    private func makeLinks() throws -> (
        links: AppLinks, gallery: DrawingsWindow, library: LibraryWindow, tasks: TasksWindow, bookmarks: BookmarksWindow
    ) {
        let root = FileManager.default.temporaryDirectory
            .appending(path: "AppNavigationTests-\(UUID().uuidString)", directoryHint: .isDirectory)
        let drawings = root.appending(path: "Drawings", directoryHint: .isDirectory)
        try FileManager.default.createDirectory(at: drawings, withIntermediateDirectories: true)
        let store = DrawingStore(directory: drawings, cacheDirectory: root.appending(path: "Caches"))
        try store.save(Editor().save(), as: "sample")
        let gallery = DrawingsWindow(over: DrawingsModel(store: store))
        let library = LibraryModel(
            core: try Library.open(root: root.appending(path: "Books").path),
            coversFolder: root.appending(path: "Covers"),
            defaults: UserDefaults(suiteName: root.lastPathComponent)!)
        let tasks = TasksModel(store: try TaskStore.withFilters(root: root.appending(path: "Tasks").path))
        let window = TasksWindow(over: tasks)
        window.list = .filter(tasks.filters[0].id)
        let bookmarks = BookmarksWindow(
            over: BookmarksModel(store: try BookmarkStore.open(root: root.appending(path: "Bookmarks").path)))
        let notes = NotesModel(store: try NoteStore.open(root: root.appending(path: "Notes").path))
        let books = LibraryWindow(over: library)
        let links = AppLinks(
            navigation: AppNavigation(remembering: device()), drawings: gallery, books: books, tasks: window,
            notes: NotesWindow(over: notes), bookmarks: bookmarks)
        return (links, gallery, books, window, bookmarks)
    }

    @Test func aDrawingLinkOpensTheDrawingAndAnUnknownOneShowsTheGallery() throws {
        let (links, gallery, _, _, _) = try makeLinks()
        let id = try #require(gallery.model.drawings.first?.id)

        links.follow(URL(string: "penta://drawings/\(id)")!)
        #expect(links.navigation.selected == .drawings)
        #expect(gallery.open != nil)

        links.follow(URL(string: "penta://drawings/unknown")!)
        #expect(links.navigation.selected == .drawings)
        #expect(gallery.open == nil)
    }

    @Test func aNoteLinkOpensTheNoteAndAnUnknownOneLeavesTheList() throws {
        let (links, _, _, _, _) = try makeLinks()
        links.notes.add()
        let id = try #require(links.notes.openID)
        links.notes.model.save(id: id, title: "Plans", body: "")  // an empty Note is discarded when left
        links.notes.openID = nil

        links.follow(URL(string: "penta://notes/\(id)")!)
        #expect(links.navigation.selected == .notes)
        #expect(links.notes.openID == id)

        links.notes.openID = nil
        links.follow(URL(string: "penta://notes/unknown")!)
        #expect(links.notes.openID == nil)
    }

    @Test func aBookLinkOpensTheBookAndAnUnknownOneShowsTheGallery() async throws {
        let (links, gallery, library, _, _) = try makeLinks()
        guard case .imported(let book) = await library.model.import(try writePDF(named: "book.pdf")) else {
            Issue.record("expected the Book to be imported")
            return
        }

        links.follow(URL(string: "penta://books/\(book.id)")!)
        #expect(links.navigation.selected == .books)
        #expect(library.open == book)

        links.follow(URL(string: "penta://books/unknown")!)
        #expect(links.navigation.selected == .books)
        #expect(library.open == nil)
        #expect(gallery.open == nil)
    }

    @Test func aTaskLinkOpensTheTaskOverTheShownFilterIfItShowsItElseTheFirstFilterThatDoes() throws {
        let (links, _, _, tasks, _) = try makeLinks()  // Filters: All Tasks, Active, Backlog
        let filters = tasks.model.filters
        let all = filters[0].id
        tasks.model.add(title: "Later", tags: ["backlog"])
        let id = try #require(tasks.tasks.first?.id)

        // The shown Filter shows the Task.
        tasks.list = .filter(filters[2].id)
        links.follow(URL(string: "penta://tasks/\(id)")!)
        #expect(links.navigation.selected == .tasks)
        #expect(tasks.list == .filter(filters[2].id))
        #expect(tasks.editing == [id])

        // It doesn't: the first Filter in order that does.
        tasks.list = .filter(filters[1].id)
        links.follow(URL(string: "penta://tasks/\(id)")!)
        #expect(tasks.list == .filter(all))
        #expect(tasks.editing == [id])

        tasks.list = .filter(filters[1].id)
        links.follow(URL(string: "penta://tasks/unknown")!)
        #expect(tasks.list == .filters)
        #expect(tasks.editing.isEmpty)
    }

    @Test func aContextLinkToTasksClosesAnOpenTask() throws {
        let (links, _, _, tasks, _) = try makeLinks()
        tasks.model.add(title: "Now")
        links.follow(URL(string: "penta://tasks/\(tasks.tasks[0].id)")!)
        links.follow(URL(string: "penta://tasks")!)
        #expect(tasks.editing.isEmpty)
    }

    @Test func aLinkToAClosedSubtaskOpensNoSheet() throws {
        let (links, _, _, tasks, _) = try makeLinks()
        tasks.model.add(title: "Parent")
        _ = tasks.model.addSubtask(title: "Sub", under: tasks.tasks[0])
        let sub = tasks.tasks[1]
        tasks.model.close(sub, as: .done)
        tasks.model.commit()

        links.follow(URL(string: "penta://tasks/\(sub.id)")!)
        #expect(tasks.editing.isEmpty)
    }

    @Test func aBookmarkLinkOpensItsDetailsAndAMissingOneLeavesTheListShown() async throws {
        let (links, _, _, _, bookmarks) = try makeLinks()
        let draft = SaveDraft(
            address: "https://example.com/a",
            details: Details(
                title: "A", site: "", cover: nil, excerpt: "", author: "", published: ""), images: [:],
            article: Article(markdown: "", readsLikeArticle: false, images: []), failure: nil)
        let id = try #require(bookmarks.model.save(draft, title: "", keepsArticle: false)).id

        links.follow(URL(string: "penta://bookmarks/\(id)")!)
        #expect(links.navigation.selected == .bookmarks)
        #expect(bookmarks.detailsID == id)

        links.follow(URL(string: "penta://bookmarks/missing")!)
        #expect(links.navigation.selected == .bookmarks)
        #expect(bookmarks.detailsID == nil && bookmarks.openID == nil)
    }

    @Test func theSidebarSelectsTheShownListOfTasksButAStackOnlyTheContext() {
        #expect(TabDestination(selected: .tasks, list: .filters, isStacked: false) == .filters)
        #expect(TabDestination(selected: .tasks, list: .filter("a"), isStacked: false) == .filter("a"))
        #expect(TabDestination(selected: .tasks, list: .filter("a"), isStacked: true) == .context(.tasks))
        #expect(TabDestination(selected: .notes, list: .filter("a"), isStacked: false) == .context(.notes))
    }

    @Test func pickingARowShowsItsListInTasksAndAContextLeavesTheListAlone() throws {
        let navigation = AppNavigation(remembering: nil)
        let model = TasksModel(
            store: try TaskStore.withFilters(
                root: FileManager.default.temporaryDirectory
                    .appending(path: "tab-\(UUID().uuidString)").path))
        let tasks = TasksWindow(over: model)
        let filter = model.filters[1].id
        navigation.selected = .notes
        TabDestination.filter(filter).select(in: navigation, tasks: tasks)
        #expect(navigation.selected == .tasks && tasks.list == .filter(filter))
        TabDestination.filters.select(in: navigation, tasks: tasks)
        #expect(tasks.list == .filters)
        TabDestination.filter(filter).select(in: navigation, tasks: tasks)
        TabDestination.context(.books).select(in: navigation, tasks: tasks)
        #expect(navigation.selected == .books && tasks.list == .filter(filter))
    }
}
