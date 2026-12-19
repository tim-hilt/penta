import Foundation
import Observation

/// What one Window shows of Bookmarks: the Tag filter, the open Bookmark (its Article) and the Bookmark whose
/// Details are shown. Each Window creates its own over the shared `BookmarksModel`, which keeps the Bookmarks
/// and tells the Windows of what concerns them, so that a Bookmark Saved in one Window shows in the other's list.
@MainActor @Observable
final class BookmarksWindow {
    let model: BookmarksModel

    /// The Tag the list is narrowed to, if any.
    var tagFilter: String?

    /// The Bookmarks the list shows: those carrying `tagFilter`, or all.
    var shown: [Bookmark] { model.bookmarks(tagged: tagFilter) }

    /// The Bookmark whose Article the Reader shows, if any.
    var openID: String?

    /// The Bookmark whose Details are shown, if any.
    var detailsID: String?

    /// Article Search's query to open the Reader with, for UI tests and screenshots.
    @ObservationIgnored var launchFind: String?

    init(over model: BookmarksModel) {
        self.model = model
        model.register(self)
    }

    /// A Link to a Bookmark: its Details over the list, with no Reader open. One that is gone leaves
    /// just the list; `nil` does the same.
    func openLinked(id: String?) {
        openID = nil
        detailsID = id.flatMap { id in model.bookmarks.contains { $0.id == id } ? id : nil }
    }

    /// Opens the Bookmark: its Article in the Reader, else its Details.
    func show(_ bookmark: Bookmark) {
        if bookmark.hasArticle {
            detailsID = nil
            openID = bookmark.id
        } else {
            openLinked(id: bookmark.id)
        }
    }

    /// What is pushed over the list: the Reader of `openID`.
    var pushedPath: [String] {
        get { openID.map { [$0] } ?? [] }
        set { openID = newValue.last }
    }

    // MARK: Told by the model

    /// The Bookmark `id` is Deleted: it closes where it is open or shows its Details.
    func close(id: String) {
        if openID == id { openID = nil }
        if detailsID == id { detailsID = nil }
    }

    /// Sync may have Deleted the open Bookmark or Dropped its Article, or Deleted the one whose Details show:
    /// they close.
    func closeIfGone() {
        let bookmarks = model.bookmarks
        if let openID, !bookmarks.contains(where: { $0.id == openID && $0.hasArticle }) { self.openID = nil }
        if let detailsID, !bookmarks.contains(where: { $0.id == detailsID }) { self.detailsID = nil }
    }
}

extension BookmarksWindow {
    /// The Window's Bookmarks for this launch. For UI tests and screenshots (`-UITesting…`) it opens the
    /// first Article in the Reader with `-UITestingOpenArticle` (with sample Markup, and `-UITestingFindInArticle`
    /// searching it for "the"), or its Details with `-UITestingOpenBookmarkDetails`.
    static func forLaunch(over model: BookmarksModel) -> BookmarksWindow {
        let window = BookmarksWindow(over: model)
        let arguments = ProcessInfo.processInfo.arguments
        let firstArticle = model.bookmarks.first { $0.hasArticle }
        if arguments.contains("-UITestingOpenArticle") || arguments.contains("-UITestingFindInArticle") {
            window.openID = firstArticle?.id
        }
        if arguments.contains("-UITestingFindInArticle") { window.launchFind = "the" }
        if arguments.contains("-UITestingOpenBookmarkDetails") { window.detailsID = firstArticle?.id }
        return window
    }
}
