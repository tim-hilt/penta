import Foundation
import Testing

@testable import penta

/// An Item is open in at most one Window: two Windows over the same models and one `OpenItems`.
@MainActor @Suite struct OpenItemsTests {
    /// A Window's links, and how often it was brought to the front.
    @MainActor private final class Window {
        let links: AppLinks
        private(set) var fronted = 0

        init(_ links: AppLinks) {
            self.links = links
            links.register { [unowned self] in fronted += 1 }
        }

        func follow(_ context: AppContext, _ id: String) {
            links.follow(URL(string: "penta://\(context.rawValue)/\(id)")!)
        }

        /// What reaches the app from outside, which reached this Window.
        func arrive(_ context: AppContext, _ id: String) {
            links.arrive(.link(URL(string: "penta://\(context.rawValue)/\(id)")!))
        }

        /// Leaves the Item to the Context's list; a Note is closed by its view, not by a link.
        func showList(of context: AppContext) {
            links.follow(URL(string: "penta://\(context.rawValue)")!)
            links.notes.openID = nil
        }

        func isOpen(_ context: AppContext, _ id: String) -> Bool { links.current == .init(context: context, id: id) }
    }

    /// The shared models, each Context with one Item, and the Windows over them.
    @MainActor private struct Setup {
        let a: Window
        let b: Window
        let ids: [AppContext: String]

        init() async throws {
            let root = FileManager.default.temporaryDirectory
                .appending(path: "OpenItemsTests-\(UUID().uuidString)", directoryHint: .isDirectory)
            let drawingsFolder = root.appending(path: "Drawings", directoryHint: .isDirectory)
            try FileManager.default.createDirectory(at: drawingsFolder, withIntermediateDirectories: true)
            let store = DrawingStore(directory: drawingsFolder, cacheDirectory: root.appending(path: "Caches"))
            // Not empty: an empty Drawing is removed when left.
            try store.save(try SampleDrawing.makeEditor().save(), as: "sample")
            let drawings = DrawingsModel(store: store)
            let library = LibraryModel(
                core: try Library.open(root: root.appending(path: "Books").path),
                coversFolder: root.appending(path: "Covers"),
                defaults: UserDefaults(suiteName: root.lastPathComponent)!)
            let tasks = TasksModel(store: try TaskStore.withFilters(root: root.appending(path: "Tasks").path))
            let bookmarks = BookmarksModel(store: try BookmarkStore.open(root: root.appending(path: "Bookmarks").path))
            let notes = NotesModel(store: try NoteStore.open(root: root.appending(path: "Notes").path))

            var ids: [AppContext: String] = [:]
            drawings.reload()
            ids[.drawings] = try #require(drawings.drawings.first).id
            guard case .imported(let book) = await library.import(try writePDF(named: "book.pdf")) else {
                throw CocoaError(.fileReadUnknown)
            }
            ids[.books] = book.id
            tasks.add(title: "Now")
            ids[.tasks] = try #require(tasks.openTasks().first).id
            let draft = SaveDraft(
                address: "https://example.com/a",
                details: Details(title: "A", site: "", cover: nil, excerpt: "", author: "", published: ""),
                images: [:], article: Article(markdown: "", readsLikeArticle: false, images: []), failure: nil)
            ids[.bookmarks] = try #require(bookmarks.save(draft, title: "", keepsArticle: false)).id
            let writer = NotesWindow(over: notes)
            writer.add()
            let note = try #require(writer.openID)
            notes.save(id: note, title: "Plans", body: "")
            writer.openID = nil
            ids[.notes] = note
            self.ids = ids

            let record = OpenItems()
            func window() -> Window {
                let tasksWindow = TasksWindow(over: tasks)
                tasksWindow.list = .filter(tasks.filters[0].id)
                return Window(
                    AppLinks(
                        navigation: AppNavigation(remembering: nil), drawings: DrawingsWindow(over: drawings),
                        books: LibraryWindow(over: library), tasks: tasksWindow, notes: NotesWindow(over: notes),
                        bookmarks: BookmarksWindow(over: bookmarks), openItems: record))
            }
            a = window()
            b = window()
        }
    }

    @Test(arguments: AppContext.allCases)
    func anItemOpenInOneWindowBringsThatWindowForwardAndLeavesTheOtherAsItWas(context: AppContext) async throws {
        let setup = try await Setup()
        let id = try #require(setup.ids[context])
        setup.b.links.navigation.selected = .notes

        setup.a.follow(context, id)
        setup.b.follow(context, id)

        #expect(setup.a.isOpen(context, id) && setup.a.fronted == 1)
        #expect(setup.b.links.current == nil && setup.b.fronted == 0)
        #expect(setup.b.links.navigation.selected == .notes)
    }

    @Test(arguments: AppContext.allCases)
    func anItemClosedInItsWindowOpensInTheOther(context: AppContext) async throws {
        let setup = try await Setup()
        let id = try #require(setup.ids[context])
        setup.a.follow(context, id)
        setup.a.showList(of: context)

        setup.b.follow(context, id)

        #expect(setup.b.isOpen(context, id) && setup.a.fronted == 0)
    }

    @Test func anItemOfAClosedWindowOpensInTheOther() async throws {
        let setup = try await Setup()
        let id = try #require(setup.ids[.notes])
        setup.a.follow(.notes, id)

        setup.a.links.unregister()
        setup.b.follow(.notes, id)

        #expect(setup.b.isOpen(.notes, id))
    }

    @Test func aWindowFollowingALinkToItsOwnItemKeepsIt() async throws {
        let setup = try await Setup()
        let id = try #require(setup.ids[.tasks])
        setup.a.follow(.tasks, id)
        setup.a.follow(.tasks, id)
        #expect(setup.a.isOpen(.tasks, id) && setup.a.fronted == 0)
    }

    @Test(arguments: AppContext.allCases)
    func aLinkActsInTheWindowInFrontOnly(context: AppContext) async throws {
        let setup = try await Setup()
        let id = try #require(setup.ids[context])
        setup.a.links.becameFront()
        setup.b.links.becameFront()

        setup.a.arrive(context, id)

        #expect(setup.b.isOpen(context, id))
        #expect(setup.a.links.current == nil && setup.a.fronted == 0 && setup.b.fronted == 0)
    }

    @Test func aLinkToAnItemOpenInAnotherWindowBringsThatForwardAndLeavesTheFrontOneAsItWas() async throws {
        let setup = try await Setup()
        let id = try #require(setup.ids[.notes])
        setup.a.follow(.notes, id)
        setup.b.links.becameFront()
        setup.b.links.navigation.selected = .tasks

        setup.b.arrive(.notes, id)

        #expect(setup.a.isOpen(.notes, id) && setup.a.fronted == 1)
        #expect(setup.b.links.current == nil && setup.b.links.navigation.selected == .tasks)
    }

    @Test func aBookmarkFromTheShareExtensionShowsInTheWindowInFrontOnce() async throws {
        let setup = try await Setup()
        let id = try #require(setup.ids[.bookmarks])
        let bookmark = try #require(setup.a.links.bookmarks.model.bookmarks(tagged: nil).first { $0.id == id })
        setup.b.links.becameFront()

        setup.a.links.arrive(.bookmark(bookmark))

        #expect(setup.b.isOpen(.bookmarks, id))
        #expect(setup.a.links.current == nil && setup.a.links.navigation.selected != .bookmarks)
    }

    @Test func aWindowThatClosedIsNoLongerInFront() async throws {
        let setup = try await Setup()
        let id = try #require(setup.ids[.notes])
        setup.b.links.becameFront()
        setup.b.links.unregister()

        setup.a.arrive(.notes, id)

        #expect(setup.a.isOpen(.notes, id))
    }
}
