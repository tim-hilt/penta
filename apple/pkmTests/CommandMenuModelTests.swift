import Foundation
import Testing

@testable import pkm

@MainActor @Suite struct CommandMenuModelTests {
    let root = FileManager.default.temporaryDirectory
        .appending(path: UUID().uuidString, directoryHint: .isDirectory)

    /// A menu over a Note "Apple pie", a Note "Banana bread" and a Task "Apple juice", whose search
    /// `gate` can hold back for a query.
    func openModel(
        drawings: [CommandDrawing] = [], from context: AppContext = .notes,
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
            tasks: tasks, notes: notes, bookmarks: bookmarks, drawings: drawings, from: context)
        guard let held else { return menu }
        return CommandMenuModel { query in
            if query == held { gate.wait() }
            return try CommandSearch.start(
                tasks: tasks, notes: notes, bookmarks: bookmarks, drawings: drawings, from: .notes,
                field: TaskQuickAdd.typed(query))
        }
    }

    @Test func itOpensEmpty() throws {
        let model = try openModel()
        #expect(model.query == "")
        #expect(model.items.isEmpty)
        #expect(model.selectedItem == nil)
    }

    @Test func typingFindsItemsOfEveryContextAndTheFirstIsSelected() async throws {
        let model = try openModel(drawings: [CommandDrawing(id: "d1", name: "Apple sketch", changed: "")])
        model.query = "apple"
        await model.settle()

        #expect(Set(model.items.map(\.title)) == ["Apple pie", "Apple juice", "Apple sketch"])
        // From Notes, so that its Items come first.
        #expect(model.items.first?.title == "Apple pie")
        #expect(model.selection == 0)
        #expect(!model.isSearching)
    }

    @Test func textMatchesAreFoundWithTheirSnippet() async throws {
        let model = try openModel()
        model.query = "walnut"
        await model.settle()

        let item = try #require(model.items.first)
        #expect(item.title == "Banana bread")
        #expect(item.snippet == "with walnuts")
    }

    @Test func theArrowKeysMoveTheSelectionWithinTheList() async throws {
        let model = try openModel()
        model.query = "apple"
        await model.settle()

        model.moveSelection(by: -1)
        #expect(model.selection == 0)
        model.moveSelection(by: 1)
        #expect(model.selection == 1)
        model.moveSelection(by: 10)
        #expect(model.selection == model.items.count - 1)
        model.query = "banana"
        #expect(model.selection == 0)
    }

    @Test func anItemOpensThroughItsLink() async throws {
        let model = try openModel()
        model.query = "juice"
        await model.settle()

        let item = try #require(model.selectedItem)
        #expect(item.link.absoluteString == "pkm://tasks/\(item.id)")
    }

    @Test func aStaleQueryNeverShowsItsResults() async throws {
        let gate = DispatchSemaphore(value: 0)
        let model = try openModel(holding: "pie", until: gate)

        model.query = "pie"  // its search is held back
        model.query = "walnut"
        await model.settle()
        #expect(model.items.map(\.title) == ["Banana bread"])

        gate.signal()  // the search for "pie" goes on
        try await Task.sleep(for: .milliseconds(200))
        #expect(model.items.map(\.title) == ["Banana bread"])
    }

    @Test func clearingTheFieldClearsTheResults() async throws {
        let model = try openModel()
        model.query = "apple"
        await model.settle()
        model.query = ""
        await model.settle()
        #expect(model.items.isEmpty)
    }
}

extension TaskQuickAdd {
    /// A field with `text` typed in.
    fileprivate static func typed(_ text: String) -> TaskQuickAdd {
        let field = TaskQuickAdd()
        field.replace(start: 0, end: UInt32(text.utf16.count), with: text)
        return field
    }
}
