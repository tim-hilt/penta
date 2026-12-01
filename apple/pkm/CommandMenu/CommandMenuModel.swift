import Foundation
import Observation

/// The Command Menu's state: what is typed and the Items found for it, one of them selected.
/// Every rule of finding and ranking lives in the core's `CommandSearch`; this only runs it off
/// the main thread, in slices, and drops a search the next keystroke made stale.
@MainActor @Observable
final class CommandMenuModel {
    /// Starts the core's search for a query.
    typealias Start = @Sendable (_ query: String) throws -> CommandSearch

    /// What is typed; changing it restarts the search and selects the first row.
    var query = "" {
        didSet { if query != oldValue { restart() } }
    }

    /// The Items found so far, best first.
    private(set) var items: [CommandItem] = []

    /// The row Return opens: an index into `items`.
    private(set) var selection = 0

    /// Whether texts are still being scanned for the query.
    private(set) var isSearching = false

    @ObservationIgnored private let start: Start
    @ObservationIgnored private var task: Task<Void, Never>?
    /// Counts the searches started: a result of an older one is never shown.
    @ObservationIgnored private var generation = 0

    /// How many Notes and Bookmarks a slice scans before the next keystroke is looked for.
    private nonisolated static let slice: UInt32 = 100

    init(start: @escaping Start) {
        self.start = start
    }

    /// The menu over the stores, opened from `context`; `drawings` are named by the Gallery.
    convenience init(
        tasks: TaskStore, notes: NoteStore, bookmarks: BookmarkStore, drawings: [CommandDrawing],
        from context: AppContext
    ) {
        self.init { query in
            let field = TaskQuickAdd()
            field.replace(start: 0, end: UInt32(query.utf16.count), with: query)
            return try CommandSearch.start(
                tasks: tasks, notes: notes, bookmarks: bookmarks, drawings: drawings,
                from: context.commandContext, field: field)
        }
    }

    /// The row Return opens, if there is one.
    var selectedItem: CommandItem? { items.indices.contains(selection) ? items[selection] : nil }

    /// Moves the selection by `offset` rows, staying within the list.
    func moveSelection(by offset: Int) {
        selection = min(max(selection + offset, 0), max(items.count - 1, 0))
    }

    /// Selects the row `index`.
    func select(_ index: Int) {
        if items.indices.contains(index) { selection = index }
    }

    /// Stops searching, for when the menu closes.
    func cancel() {
        task?.cancel()
        generation += 1
        isSearching = false
    }

    /// Returns once the search for the current `query` is over. For tests.
    func settle() async {
        await task?.value
    }

    private func restart() {
        task?.cancel()
        generation += 1
        selection = 0
        isSearching = true
        let (generation, query, start) = (generation, query, start)
        task = Task.detached(priority: .userInitiated) { [weak self] in
            guard let search = try? start(query) else {
                await self?.show([], generation: generation, isDone: true)
                return
            }
            var more = true
            while more {
                if Task.isCancelled { return }
                // The names at once, then the texts as they are scanned.
                await self?.show(search.items(), generation: generation, isDone: false)
                more = search.step(items: Self.slice)
            }
            if Task.isCancelled { return }
            await self?.show(search.items(), generation: generation, isDone: true)
        }
    }

    private func show(_ found: [CommandItem], generation: Int, isDone: Bool) {
        guard generation == self.generation else { return }
        if found != items {
            items = found
            selection = min(selection, max(found.count - 1, 0))
        }
        isSearching = !isDone
    }
}

extension AppContext {
    /// The Context's counterpart in the Command Menu; Books are not searched there yet.
    var commandContext: CommandContext? {
        switch self {
        case .tasks: .tasks
        case .notes: .notes
        case .drawings: .drawings
        case .bookmarks: .bookmarks
        case .books: nil
        }
    }
}

extension CommandContext {
    var appContext: AppContext {
        switch self {
        case .tasks: .tasks
        case .notes: .notes
        case .drawings: .drawings
        case .bookmarks: .bookmarks
        }
    }

    /// What one Item of it is called, as VoiceOver reads it.
    var kind: LocalizedStringResource {
        switch self {
        case .tasks: "Task"
        case .notes: "Note"
        case .drawings: "Drawing"
        case .bookmarks: "Bookmark"
        }
    }
}

extension CommandItem {
    /// The `pkm://` link that opens the Item, as from anywhere else.
    var link: URL {
        URL(
            string:
                "pkm://\(context.appContext.rawValue)/\(id.addingPercentEncoding(withAllowedCharacters: .urlPathAllowed) ?? id)"
        )!
    }
}

extension Gallery {
    /// The Drawings by name, for the Command Menu; one that is not a Drawing cannot be opened and is left out.
    var commandDrawings: [CommandDrawing] {
        drawings.compactMap { entry in
            entry.itemID.map {
                CommandDrawing(id: $0, name: entry.name, changed: entry.modified.formatted(.iso8601))
            }
        }
    }
}
