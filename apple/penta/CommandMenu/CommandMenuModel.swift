import Foundation
import Observation

/// The Command Menu's state: what is typed (a Quick Add field) and the rows found for it, one of
/// them selected. Every rule of finding and ranking lives in the core's `CommandSearch`; this
/// only runs it off the main thread, in slices, and drops a search the next keystroke made stale.
@MainActor @Observable
final class CommandMenuModel {
    /// Starts the core's search for what is typed in a field.
    typealias Start = @Sendable (_ field: TaskQuickAdd) throws -> CommandSearch

    /// What is typed, with its Shortcuts: Quick Add for a new Task.
    let field: TaskQuickAdd

    /// The field's Title (its text without Shortcuts), as the field keeps it up to date.
    var title = ""

    /// Changes when the field must redraw because it was replaced from outside.
    private(set) var revision = 0

    /// The rows found so far, best first: Commands, then Items.
    private(set) var rows: [CommandRow] = []

    /// The row Return runs: an index into `rows`.
    private(set) var selection = 0

    /// The Appearance to show without keeping it: the one the selected row is, while the menu is
    /// open. Moving to another row, or closing, brings the kept one back.
    var previewed: Appearance? {
        guard isOpen, case .command(let action, _, _)? = selectedRow else { return nil }
        return action.keptAppearance
    }

    /// Whether texts are still being scanned for what is typed.
    private(set) var isSearching = false

    @ObservationIgnored private var isOpen = true

    /// What the last search was started for: the Title and the Tags, all it looks for.
    @ObservationIgnored private var searched: (title: String, tags: [String])?
    @ObservationIgnored private let start: Start
    @ObservationIgnored private var task: Task<Void, Never>?
    /// Counts the searches started: a result of an older one is never shown.
    @ObservationIgnored private var generation = 0

    /// How many Notes and Bookmarks a slice scans before the next keystroke is looked for.
    private nonisolated static let slice: UInt32 = 100

    init(field: TaskQuickAdd = TaskQuickAdd(), start: @escaping Start) {
        self.field = field
        self.start = start
    }

    /// The menu over the stores, opened from `context`; `drawings` and `books` are named by the
    /// Gallery and the Library, `clipboard` is the text on the clipboard, `appearance` is
    /// the kept one; `recent` are the Items opened
    /// last, listed for an empty field; `drawingOpen` is whether a Drawing is open, which Save As…
    /// and Save a Copy… act on.
    convenience init(
        tasks: TaskStore, notes: NoteStore, bookmarks: BookmarkStore, drawings: [CommandDrawing],
        books: [CommandBook] = [], from context: AppContext, clipboard: String = "",
        appearance: Appearance = .system,
        recent: [CommandRecent] = [], drawingOpen: Bool = false
    ) {
        self.init { field in
            try CommandSearch.start(
                tasks: tasks, notes: notes, bookmarks: bookmarks,
                opened: CommandOpened(
                    drawings: drawings, books: books, from: context.commandContext, clipboard: clipboard,
                    appearance: appearance.commandAppearance,
                    recent: recent, drawingOpen: drawingOpen),
                field: field)
        }
    }

    /// Replaces everything typed.
    func type(_ text: String) {
        field.replace(start: 0, end: UInt32(field.text().utf16.count), with: text)
        revision += 1
        fieldChanged()
    }

    /// The field's text or Shortcuts may have changed: searches again if what is looked for did.
    func fieldChanged() {
        let now = (title: field.title(), tags: field.tags())
        guard now.title != searched?.title || now.tags != searched?.tags else { return }
        searched = now
        restart()
    }

    /// The row Return runs, if there is one.
    var selectedRow: CommandRow? { rows.indices.contains(selection) ? rows[selection] : nil }

    /// Moves the selection by `offset` rows, staying within the list.
    func moveSelection(by offset: Int) {
        selection = min(max(selection + offset, 0), max(rows.count - 1, 0))
    }

    /// Selects the row `index`.
    func select(_ index: Int) {
        if rows.indices.contains(index) { selection = index }
    }

    /// The row at `index` was tapped: returns it to run, except that an Appearance not yet
    /// selected is only selected, so that the first tap previews it and a second keeps it.
    func tap(_ index: Int) -> CommandRow? {
        guard rows.indices.contains(index) else { return nil }
        if case .command(let action, _, _) = rows[index], action.keptAppearance != nil, index != selection {
            selection = index
            return nil
        }
        return rows[index]
    }

    /// Stops searching and drops the preview, for when the menu closes.
    func cancel() {
        isOpen = false
        task?.cancel()
        generation += 1
        isSearching = false
    }

    /// Returns once the search for what is typed is over. For tests.
    func settle() async {
        await task?.value
    }

    private func restart() {
        task?.cancel()
        generation += 1
        selection = 0
        isSearching = true
        // What is typed now, whatever is typed while the search runs.
        let (generation, start, field) = (generation, start, field.snapshot())
        task = Task.detached(priority: .userInitiated) { [weak self] in
            guard let search = try? start(field) else {
                await self?.show([], generation: generation, isDone: true)
                return
            }
            var more = true
            while more {
                if Task.isCancelled { return }
                // The names at once, then the texts as they are scanned.
                await self?.show(search.rows(), generation: generation, isDone: false)
                more = search.step(items: Self.slice)
            }
            if Task.isCancelled { return }
            await self?.show(search.rows(), generation: generation, isDone: true)
        }
    }

    private func show(_ found: [CommandRow], generation: Int, isDone: Bool) {
        guard generation == self.generation else { return }
        if found != rows {
            rows = found
            selection = min(selection, max(found.count - 1, 0))
        }
        isSearching = !isDone
    }
}

extension AppContext {
    /// The Context's counterpart in the Command Menu.
    var commandContext: CommandContext {
        switch self {
        case .tasks: .tasks
        case .notes: .notes
        case .drawings: .drawings
        case .bookmarks: .bookmarks
        case .books: .books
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
        case .books: .books
        }
    }

    /// What one Item of it is called, as VoiceOver reads it.
    var kind: LocalizedStringResource {
        switch self {
        case .tasks: "Task"
        case .notes: "Note"
        case .drawings: "Drawing"
        case .bookmarks: "Bookmark"
        case .books: "Book"
        }
    }
}

extension CommandItem {
    /// The `penta://` link that opens the Item, as from anywhere else.
    var link: URL {
        URL(
            string:
                "penta://\(context.appContext.rawValue)/\(id.addingPercentEncoding(withAllowedCharacters: .urlPathAllowed) ?? id)"
        )!
    }
}

extension DrawingsModel {
    /// The Drawings by name, for the Command Menu; one that is not a Drawing cannot be opened and is left out.
    var commandDrawings: [CommandDrawing] {
        drawings.compactMap { entry in
            entry.itemID.map {
                CommandDrawing(id: $0, name: entry.name, changed: entry.modified.formatted(.iso8601))
            }
        }
    }
}

extension LibraryModel {
    /// The Books by Title, file name and Author, for the Command Menu.
    var commandBooks: [CommandBook] {
        books.map {
            CommandBook(
                id: $0.id, title: $0.title, fileName: URL(filePath: $0.path).lastPathComponent,
                author: $0.author ?? "",
                changed: Date(timeIntervalSince1970: Double($0.imported) / 1000).formatted(.iso8601))
        }
    }
}

extension CommandAction {
    /// The Appearance the Command keeps, if it keeps one.
    var keptAppearance: Appearance? {
        if case .appearance(let appearance) = self { appearance.appearance } else { nil }
    }
}

extension Appearance {
    var commandAppearance: CommandAppearance {
        switch self {
        case .system: .system
        case .light: .light
        case .dark: .dark
        }
    }
}

extension CommandAppearance {
    var appearance: Appearance {
        switch self {
        case .system: .system
        case .light: .light
        case .dark: .dark
        }
    }
}

extension CommandSearch {
    /// `start` over the objects themselves, which `start` takes by their handles until the
    /// Command Menu has the generated bindings too.
    static func start(
        tasks: TaskStore, notes: NoteStore, bookmarks: BookmarkStore, opened: CommandOpened, field: TaskQuickAdd
    ) throws -> CommandSearch {
        try tasks.withHandle { tasks in
            try notes.withHandle { notes in
                try bookmarks.withHandle { bookmarks in
                    try field.withHandle { field in
                        try start(tasks: tasks, notes: notes, bookmarks: bookmarks, opened: opened, field: field)
                    }
                }
            }
        }
    }
}
