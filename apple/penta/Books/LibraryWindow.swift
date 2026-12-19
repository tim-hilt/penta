import Foundation
import Observation

/// What one Window shows of Books: the open Book and the file picker for an Import. Each Window creates its own
/// over the shared `LibraryModel`, which keeps the Books, Imports and Reading Progress for all of them.
@MainActor @Observable
final class LibraryWindow {
    let model: LibraryModel

    /// Whether the Gallery shows the system's file picker for an Import; the Command Menu opens it too.
    var isChoosingFiles = false

    private var openID: String?

    init(over model: LibraryModel) { self.model = model }

    /// The Book that fills the Window, if any. A Book that leaves the Library meanwhile closes by itself.
    var open: Book? { openID.flatMap(model.book(id:)) }

    /// Opens the Book with `id`; nothing happens if it isn't in the Library.
    func openBook(id: String) {
        if model.book(id: id) != nil { openID = id }
    }

    func closeBook() { openID = nil }
}

extension LibraryWindow {
    /// The Window's Books for this launch. For UI tests and screenshots it opens the first Book in the Reader
    /// when launched with `-UITestingOpenReader`.
    static func forLaunch(over model: LibraryModel) -> LibraryWindow {
        let window = LibraryWindow(over: model)
        if ProcessInfo.processInfo.arguments.contains("-UITestingOpenReader"), let first = model.books.first {
            window.openBook(id: first.id)
        }
        return window
    }
}
