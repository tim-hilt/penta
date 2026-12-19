import Foundation

/// What a `penta://` link, or a file handed over by the system, does to the window: leaves what is open, switches to the
/// Context and opens the Item it names. A link to an Item that isn't there
/// leaves its Context's Gallery shown, or for Tasks the list a Device opens on, or for Notes the list.
@MainActor
struct AppLinks {
    let navigation: AppNavigation
    let drawings: DrawingsWindow
    let books: LibraryWindow
    let tasks: TasksWindow
    let notes: NotesWindow
    let bookmarks: BookmarksWindow

    /// What the Share extension opens the app with, once it Saved or handed over something.
    static let share = URL(string: "penta://share")!

    /// `cloudFolder` is the Cloud Provider's Drawings folder on this Device, if any.
    func follow(_ url: URL, cloudFolder: URL? = nil) {
        if url.isFileURL { return open(file: url, cloudFolder: cloudFolder) }
        guard let link = navigation.follow(url) else { return }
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
