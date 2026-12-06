import Foundation

/// Where the Save sheet is. One value, so a draft and a Saved Bookmark can't both be shown. The
/// text fields the user edits (address, title, tags, Keep Article) are not part of it.
enum SaveStage: Equatable {
    /// Entering the Address; `invalid` once what was entered isn't a web address.
    case address(invalid: Bool)
    /// Downloading: `progress` is the share of downloads done, once the page is in. `adding` is the
    /// Bookmark an Article is being added to, which stays on show.
    case working(progress: Double?, adding: Bookmark? = nil)
    case draft(SaveDraft)
    /// An Address Saved already; `addingFailed` if adding its Article found no text.
    case saved(Bookmark, addingFailed: Bool)

    /// What follows preparing an Address.
    enum Next: Equatable {
        case stage(SaveStage)
        /// The sheet closes, after telling whoever asked of the Bookmark.
        case found(Bookmark)
    }

    var isWorking: Bool {
        if case .working = self { return true }
        return false
    }

    /// Whether the Address is settled, and can't be edited any more.
    var isPastAddress: Bool {
        switch self {
        case .draft, .saved, .working(_, _?): true
        case .address, .working: false
        }
    }

    /// The stage once `prepared` came back. With `reportsExisting` an existing Bookmark is handed
    /// over instead of shown.
    static func after(_ prepared: Prepared, reportsExisting: Bool) -> Next {
        switch prepared {
        case .invalid: .stage(.address(invalid: true))
        case .existing(let bookmark):
            reportsExisting ? .found(bookmark) : .stage(.saved(bookmark, addingFailed: false))
        case .draft(let draft): .stage(.draft(draft))
        }
    }

    /// Adding an Article to the shown Bookmark begins; any other stage is unchanged.
    func addingArticle() -> SaveStage {
        guard case .saved(let bookmark, _) = self else { return self }
        return .working(progress: nil, adding: bookmark)
    }

    /// The stage once adding the Article is over; any other stage is unchanged.
    func afterAddingArticle(succeeded: Bool) -> SaveStage {
        guard case .working(_, let bookmark?) = self else { return self }
        guard succeeded else { return .saved(bookmark, addingFailed: true) }
        var added = bookmark
        added.hasArticle = true
        return .saved(added, addingFailed: false)
    }
}

extension SaveDraft {
    /// Whether the Save sheet's Keep Article toggle starts on.
    var keepsArticleAtFirst: Bool { article.readsLikeArticle }
}
