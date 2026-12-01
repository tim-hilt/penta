import Foundation
import Testing

@testable import pkm

@MainActor @Suite struct CommandMenuModelTests {
    let root = FileManager.default.temporaryDirectory
        .appending(path: UUID().uuidString, directoryHint: .isDirectory)

    /// A menu over a Note "Apple pie", a Note "Banana bread" and a Task "Apple juice", whose search
    /// `gate` can hold back for a query.
    func openModel(
        drawings: [CommandDrawing] = [], books: [CommandBook] = [], from context: AppContext = .notes,
        clipboard: String = "",
        holding held: String? = nil, until gate: DispatchSemaphore = DispatchSemaphore(value: 0)
    ) throws -> CommandMenuModel {
        let tasks = try TaskStore.open(root: root.appending(path: "Tasks").path)
        let notes = try NoteStore.open(root: root.appending(path: "Notes").path)
        let bookmarks = try BookmarkStore.open(root: root.appending(path: "Bookmarks").path)
        _ = try tasks.create(title: "Apple juice", priority: 4, tags: [])
        for (title, body) in [("Apple pie", ""), ("Banana bread", "with walnuts")] {
            let note = try notes.create(tags: [])
            _ = try notes.edit(id: note.id, title: title, body: body)
        }
        let menu = CommandMenuModel(
            tasks: tasks, notes: notes, bookmarks: bookmarks, drawings: drawings, books: books, from: context,
            clipboard: clipboard)
        guard let held else { return menu }
        return CommandMenuModel { field in
            if field.text() == held { gate.wait() }
            return try CommandSearch.start(
                tasks: tasks, notes: notes, bookmarks: bookmarks,
                opened: CommandOpened(drawings: drawings, books: [], from: .notes, clipboard: ""), field: field)
        }
    }

    @Test func itOpensEmpty() throws {
        let model = try openModel()
        #expect(model.field.text() == "")
        #expect(model.rows.isEmpty)
        #expect(model.selectedRow == nil)
    }

    @Test func typingFindsItemsOfEveryContextAndTheFirstIsSelected() async throws {
        let model = try openModel(drawings: [CommandDrawing(id: "d1", name: "Apple sketch", changed: "")])
        model.type("apple")
        await model.settle()

        #expect(Set(model.items.map(\.title)) == ["Apple pie", "Apple juice", "Apple sketch"])
        // From Notes, so that its Items come first.
        #expect(model.items.first?.title == "Apple pie")
        #expect(model.selection == 0)
        #expect(!model.isSearching)
    }

    @Test func textMatchesAreFoundWithTheirSnippet() async throws {
        let model = try openModel()
        model.type("walnut")
        await model.settle()

        let item = try #require(model.items.first)
        #expect(item.title == "Banana bread")
        #expect(item.snippet == "with walnuts")
    }

    @Test func theArrowKeysMoveTheSelectionWithinTheList() async throws {
        let model = try openModel()
        model.type("apple")
        await model.settle()

        model.moveSelection(by: -1)
        #expect(model.selection == 0)
        model.moveSelection(by: 1)
        #expect(model.selection == 1)
        model.moveSelection(by: 10)
        #expect(model.selection == model.rows.count - 1)
        model.type("banana")
        #expect(model.selection == 0)
    }

    @Test func anItemOpensThroughItsLink() async throws {
        let model = try openModel()
        model.type("juice")
        await model.settle()

        guard case .item(let item) = try #require(model.selectedRow) else {
            Issue.record("an Item")
            return
        }
        #expect(item.link.absoluteString == "pkm://tasks/\(item.id)")
    }

    @Test func aStaleQueryNeverShowsItsResults() async throws {
        let gate = DispatchSemaphore(value: 0)
        let model = try openModel(holding: "pie", until: gate)

        model.type("pie")  // its search is held back
        model.type("walnut")
        await model.settle()
        #expect(model.items.map(\.title) == ["Banana bread"])

        gate.signal()  // the search for "pie" goes on
        try await Task.sleep(for: .milliseconds(200))
        #expect(model.items.map(\.title) == ["Banana bread"])
    }

    @Test func clearingTheFieldClearsTheResults() async throws {
        let model = try openModel()
        model.type("apple")
        await model.settle()
        model.type("")
        await model.settle()
        #expect(model.items.isEmpty)
    }

    @Test func commandsLeadTheItemsAndTheFirstRowIsSelected() async throws {
        let model = try openModel()
        model.type("new")
        await model.settle()

        #expect(model.commands == ["New Task", "New Note", "New Drawing"])
        guard case .command(let action, _) = try #require(model.selectedRow) else {
            Issue.record("a Command")
            return
        }
        #expect(action == .newTask(title: ""))
    }

    @Test func booksAreFoundByTitleFileNameAndAuthor() async throws {
        let books = [CommandBook(id: "b1", title: "Walden", fileName: "w.epub", author: "Thoreau", changed: "")]
        let model = try openModel(books: books)
        for query in ["walden", "w.epub", "thoreau"] {
            model.type(query)
            await model.settle()
            #expect(model.items.map(\.title) == ["Walden"], "\(query)")
        }
        #expect(model.items.first?.link.absoluteString == "pkm://books/b1")
    }

    @Test func importBookIsOfferedAndTheClipboardAddressIsSavedFirst() async throws {
        let model = try openModel(books: [], from: .books, clipboard: "https://pkm.app/x")
        model.type("")
        await model.settle()
        #expect(model.commands == ["Import Book"])

        model.type("save")
        await model.settle()
        #expect(model.commands.first == "Save Bookmark")
    }

    @Test func ignoringAShortcutSearchesAgainWithItsWordInTheText() async throws {
        let model = try openModel()
        model.type("apple p1")  // "p1" sets a Priority: it is no word to find
        await model.settle()
        #expect(!model.items.isEmpty)

        model.field.ignore(at: 6)
        model.fieldChanged()
        await model.settle()
        #expect(model.items.isEmpty)
    }
}

extension CommandMenuModel {
    /// The Items among the rows.
    var items: [CommandItem] {
        rows.compactMap { if case .item(let item) = $0 { item } else { nil } }
    }

    /// The names of the Commands among the rows.
    var commands: [String] {
        rows.compactMap { if case .command(_, let label) = $0 { label } else { nil } }
    }
}
