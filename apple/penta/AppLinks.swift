import Foundation

@MainActor extension AppLinks? {
    /// `AppLinks.open` for a row, which outside a Window (no links in the environment) just opens.
    func open(_ context: AppContext, id: String, _ open: () -> Void) {
        if let self { self.open(context, id: id, open) } else { open() }
    }
}

/// What a `penta://` link, or a file handed over by the system, does to the window (`arrive` picks the Window in front): leaves what is open, switches to the
/// Context and opens the Item it names. A link to an Item that isn't there
/// leaves its Context's Gallery shown, or for Tasks the list a Device opens on, or for Notes the list.
/// An Item open in another Window isn't opened again: that Window comes to the front (ADR-0046).
@MainActor
struct AppLinks {
    let navigation: AppNavigation
    let drawings: DrawingsWindow
    let books: LibraryWindow
    let tasks: TasksWindow
    let notes: NotesWindow
    let bookmarks: BookmarksWindow
    /// Which Window has which Item open, shared by all Windows.
    var openItems = OpenItems()

    /// What the Share extension opens the app with, once it Saved or handed over something.
    static let share = URL(string: "penta://share")!

    /// The Item in front, whichever Context and however it was opened, if any; what the Command Menu lists as
    /// recent.
    var current: OpenItems.Item? {
        if let name = drawings.open?.name, let id = drawings.model.drawings.first(where: { $0.name == name })?.itemID {
            return .init(context: .drawings, id: id)
        }
        if let id = books.open?.id { return .init(context: .books, id: id) }
        let id: String? =
            switch navigation.selected {
            case .tasks: tasks.editing.last
            case .notes: notes.openID
            case .bookmarks: bookmarks.openID ?? bookmarks.detailsID
            default: nil
            }
        return id.map { .init(context: navigation.selected, id: $0) }
    }

    /// Whether this Window has `item` open, in front or not: a Note left open behind another Context or a Book,
    /// or a Task anywhere on the sheet's stack. What other Windows can't open.
    func holds(_ item: OpenItems.Item) -> Bool {
        switch item.context {
        // By `Entry.id`, as the Gallery opens it.
        case .drawings: drawings.model.drawings.contains { $0.id == item.id && $0.name == drawings.open?.name }
        case .books: books.open?.id == item.id
        case .tasks: tasks.editing.contains(item.id)
        case .notes: notes.openID == item.id
        case .bookmarks: bookmarks.openID == item.id || bookmarks.detailsID == item.id
        }
    }

    /// What reaches the app from outside: a `penta://` link or a file (also a tapped notification, or Books the
    /// Share extension handed over), or a Bookmark the Share extension Saved.
    enum Incoming {
        case link(URL, cloudFolder: URL? = nil)
        case bookmark(Bookmark)
    }

    /// Makes this Window known to `openItems`, which brings it to the front by `bringToFront` and has it
    /// handle what arrives from outside.
    func register(bringToFront: @escaping () -> Void) {
        openItems.register(
            navigation, holds: { holds($0) }, bringToFront: bringToFront, receive: { handle($0) })
    }

    /// This Window came to the front.
    func becameFront() { openItems.becameFront(navigation) }

    /// Handles what reaches the app from outside, in the Window in front, whichever Window it reached.
    func arrive(_ incoming: Incoming) {
        if !openItems.hand(incoming, from: navigation) { handle(incoming) }
    }

    private func handle(_ incoming: Incoming) {
        switch incoming {
        case .link(let url, let cloudFolder): follow(url, cloudFolder: cloudFolder)
        case .bookmark(let bookmark): show(bookmark)
        }
    }

    /// This Window closed: its Item is free for the others.
    func unregister() { openItems.unregister(navigation) }

    /// Runs `open`, which opens Item `id` of `context` here, unless another Window has it open: that one
    /// comes to the front, and nothing here changes. For every way a row opens its Item.
    func open(_ context: AppContext, id: String, _ open: () -> Void) {
        if !isOpenElsewhere(context, id) { open() }
    }

    /// Whether another Window has the Item open, which then comes to the front.
    private func isOpenElsewhere(_ context: AppContext, _ id: String) -> Bool {
        openItems.bringToFront(.init(context: context, id: id), besides: navigation)
    }

    /// `cloudFolder` is the Cloud Provider's Drawings folder on this Device, if any.
    func follow(_ url: URL, cloudFolder: URL? = nil) {
        if url.isFileURL { return open(file: url, cloudFolder: cloudFolder) }
        guard let link = AppNavigation.link(for: url) else { return }
        if let itemID = link.itemID, isOpenElsewhere(link.context, itemID) { return }
        _ = navigation.follow(url)
        drawings.close()
        books.closeBook()
        tasks.openLinked(id: nil)
        bookmarks.openLinked(id: nil)
        guard let itemID = link.itemID else { return }
        switch link.context {
        case .drawings: drawings.openDrawing(linkedItemID: itemID)
        case .books: books.openBook(id: itemID)
        case .tasks: tasks.openLinked(id: itemID)
        case .bookmarks: bookmarks.openLinked(id: itemID)
        case .notes: if notes.model.note(id: itemID) != nil { notes.openID = itemID }
        }
    }

    /// A Bookmark the Share extension Saved: leaves what is open, shows the Bookmarks and opens it.
    func show(_ bookmark: Bookmark) {
        guard !isOpenElsewhere(.bookmarks, bookmark.id) else { return }
        navigation.isShowingSettings = false
        navigation.selected = .bookmarks
        drawings.close()
        books.closeBook()
        tasks.openLinked(id: nil)
        bookmarks.show(bookmark)
    }

    /// A `.excalidraw` file handed over by the system: shows the Drawings and opens it.
    private func open(file url: URL, cloudFolder: URL?) {
        navigation.isShowingSettings = false
        navigation.selected = .drawings
        books.closeBook()
        tasks.openLinked(id: nil)
        bookmarks.openLinked(id: nil)
        drawings.openFile(at: url, cloudFolder: cloudFolder)
    }
}
