import CoreGraphics
import Foundation
import ImageIO
import Observation

/// A page ready to Save: what the core made of the download, for the Save sheet to show.
struct SaveDraft: Equatable {
    /// Normalised.
    let address: String
    let details: Details
    /// The downloaded Cover and images of `article`, by their address; one that failed to download
    /// is missing, which leaves it out when Saved.
    let images: [String: Data]
    /// The page's text, empty where there is none, and whether it reads like an Article.
    let article: Article
    /// Why the page couldn't be read, if it couldn't; the Bookmark is then Saved with its Address only.
    let failure: String?
}

extension [String: Data] {
    /// These images, by address, as the core takes them.
    fileprivate var downloaded: [DownloadedImage] { map { DownloadedImage(address: $0.key, bytes: $0.value) } }
}

/// What preparing an Address came to.
enum Prepared: Equatable {
    case invalid
    /// Its Address is Saved already.
    case existing(Bookmark)
    case draft(SaveDraft)
}

/// The Bookmarks: their store, downloads and Markup, from the core's store. What a Window shows of them (the Tag
/// filter, the open Bookmark, the Details) is in its `BookmarksWindow`. It downloads, since only a client can, and
/// otherwise forwards to the store; every Bookmarks rule lives in the core.
@MainActor @Observable
final class BookmarksModel {
    let store: BookmarkStore
    private let download: PageDownloader
    private let parallelDownloads: Int

    /// Bookmarks Saved in another store, which `prepare` and `addArticle` take into account: the
    /// Share extension's store holds only what it Saved, and the app's Bookmarks are somewhere else.
    var savedElsewhere: [Bookmark] = []

    /// Where the Share extension hands over what it Saved and learns what is Saved; nil in tests
    /// and wherever there is no extension.
    @ObservationIgnored var handoff: ShareHandoff?

    /// Every Bookmark, newest Saved first.
    private(set) var bookmarks: [Bookmark] = []

    /// The Tags some Bookmark carries, by Relevance: what a list can be narrowed to.
    private(set) var tagsInUse: [String] = []

    /// The Bookmarks by the Tag they are narrowed to, read since the Bookmarks last changed.
    @ObservationIgnored private var tagged: [String: [Bookmark]] = [:]

    @ObservationIgnored private let windows = NSHashTable<BookmarksWindow>.weakObjects()

    /// Tells `window` of every change to the Bookmarks that concerns what it shows.
    func register(_ window: BookmarksWindow) { windows.add(window) }

    /// The Bookmarks a list shows: those carrying `tag`, or all.
    func bookmarks(tagged tag: String?) -> [Bookmark] {
        guard let tag else { return bookmarks }
        _ = bookmarks  // A cached list is stale once the Bookmarks change: views asking must hear of it.
        if let cached = tagged[tag] { return cached }
        let found = (try? store.bookmarksTagged(tag: tag)) ?? []
        tagged[tag] = found
        return found
    }

    /// Covers decoded lately, by Bookmark; the system evicts them as memory gets tight.
    @ObservationIgnored private let covers = {
        let cache = NSCache<NSString, CGImage>()
        cache.totalCostLimit = 16 << 20
        return cache
    }()

    /// `parallelDownloads` bounds the images downloaded at once, and so the memory they take.
    init(store: BookmarkStore, download: @escaping PageDownloader = Download.live, parallelDownloads: Int = 6) {
        self.store = store
        self.download = download
        self.parallelDownloads = parallelDownloads
        reload()
    }

    /// The Save sheet's first step: the Address as typed (see the core's
    /// `typedAddress`), its page, Cover and the Article's images downloaded and read. An Address Saved
    /// already isn't downloaded. A download that fails, or none for a PDF or EPUB, leaves the Address
    /// alone to be Saved; an image that fails is left out. `progress` is called with the share of
    /// downloads done, from the page on. `html` is the page as the user sees it, from a browser's
    /// Share sheet: the page isn't downloaded then, so that what is behind a login is kept, offline too.
    func prepare(_ text: String, html: String? = nil, progress: (Double) -> Void = { _ in }) async -> Prepared {
        guard let address = typedAddress(text: text), let url = URL(string: address) else { return .invalid }
        if let existing = (bookmarks + savedElsewhere).first(where: { $0.address == address }) {
            return .existing(existing)
        }
        return .draft(await fetch(address, url: url, html: html, withCover: true, progress: progress))
    }

    /// The page at `address` (`url`), or the given `html` of it, its Cover if `withCover` and the
    /// Article's images downloaded and read, as `prepare` describes.
    private func fetch(
        _ address: String, url: URL, html given: String?, withCover: Bool, progress: (Double) -> Void = { _ in }
    ) async -> SaveDraft {
        var html = ""
        var failure: String?
        if !isDocumentAddress(address: address) {
            do {
                if let given {
                    guard given.utf8.count <= Download.limit else { throw PageDownloadError.tooLarge }
                    html = given
                } else {
                    guard let page = try await download(url).html else { throw PageDownloadError.notAPage }
                    html = page
                }
            } catch {
                failure = error.localizedDescription
            }
        }
        let details = extractDetails(html: html, address: address)
        let article = readArticle(html: html, address: address)
        var wanted = article.images
        if withCover, let cover = details.cover, !wanted.contains(cover) { wanted.append(cover) }
        progress(1 / Double(wanted.count + 1))
        var images: [String: Data] = [:]
        var done = 1
        for await (address, picture) in downloadImages(wanted) {
            if let picture { images[address] = picture }
            done += 1
            progress(Double(done) / Double(wanted.count + 1))
        }
        return SaveDraft(address: address, details: details, images: images, article: article, failure: failure)
    }

    /// Downloads the images at `addresses`, a few at a time, as they finish, each stored as the
    /// core keeps images (ADR-0029), an SVG as PNG; nil for one that fails or is no picture.
    private func downloadImages(_ addresses: [String]) -> AsyncStream<(String, Data?)> {
        let download = download
        let parallelDownloads = parallelDownloads
        let svgs = SVGRenderer()
        return AsyncStream { continuation in
            let work = Task {
                await withTaskGroup(of: (String, Data?).self) { group in
                    var pending = addresses.makeIterator()
                    func next() {
                        guard let address = pending.next() else { return }
                        group.addTask {
                            guard let url = URL(string: address), let data = try? await download(url).data
                            else { return (address, nil) }
                            if let stored = StoredImage.bytes(of: data) { return (address, stored) }
                            return (address, await svgs.png(of: data))
                        }
                    }
                    for _ in 0..<parallelDownloads { next() }
                    for await done in group {
                        continuation.yield(done)
                        next()
                    }
                }
                continuation.finish()
            }
            continuation.onTermination = { _ in work.cancel() }
        }
    }

    /// Saves the page under `title` (blank keeps the page's) and `tags`, with its Article and images if
    /// `keepsArticle` (the Save sheet's toggle, which starts as `draft.article.readsLikeArticle`);
    /// the Bookmark, or the one Saved before under the same Address, which keeps its own Tags.
    @discardableResult
    func save(_ draft: SaveDraft, title: String, tags: [String] = [], keepsArticle: Bool) -> Bookmark? {
        guard
            let saved = try? store.save(
                address: draft.address, details: draft.details, title: title, tags: tags,
                article: keepsArticle ? draft.article.markdown : nil, images: draft.images.downloaded)
        else { return nil }
        reload()
        return bookmarks.first { $0.id == saved.bookmark.id } ?? saved.bookmark
    }

    /// Takes in what the Share extension Saved, and tells it what is Saved and which Tags there are,
    /// for it to find duplicates and suggest Tags: done whenever the app comes to the front or leaves it.
    /// Gives the Bookmark taken in, or that gained an Article, to open; the first if there are several.
    @discardableResult
    func exchangeWithShareExtension(tags: [String]) -> Bookmark? {
        guard let handoff else { return nil }
        var arrived: Bookmark?
        if let inbox = try? handoff.openInbox() {
            let before = Dictionary(bookmarks.map { ($0.id, $0.hasArticle) }, uniquingKeysWith: { $1 })
            if let taken = try? store.takeFrom(other: inbox), taken > 0 {
                reload()
                arrived = bookmarks.first { before[$0.id] != $0.hasArticle }
            }
        }
        handoff.publish(bookmarks, tags: tags)
        return arrived
    }

    /// Renames the Bookmark; a blank `title` changes nothing.
    func rename(id: String, to title: String) {
        _ = try? store.rename(id: id, title: title)
        reload()
    }

    /// Gives the Bookmark exactly `tags`, in one write; an invalid Tag saves nothing.
    func setTags(_ tags: [String], of id: String) {
        _ = try? store.setTags(id: id, tags: tags)
        reload()
    }

    /// Takes `tag` off every Bookmark, as part of Delete a Tag.
    func removeTagEverywhere(_ tag: String) {
        try? store.removeTagEverywhere(tag: tag)
        for window in windows.allObjects where window.tagFilter == tag { window.tagFilter = nil }
        reload()
    }

    /// A Tag was renamed on the Bookmarks' files: the Windows follow it if they were narrowed to it.
    func tagRenamed(from old: String, to new: String) {
        for window in windows.allObjects where window.tagFilter == old { window.tagFilter = new }
        reload()
    }

    /// Adds the Article of the page as it is now (or the given `html` of it, see `prepare`) to a
    /// Bookmark without one. A Bookmark Saved elsewhere gets it as a Bookmark Saved here, which the
    /// app takes in (`exchangeWithShareExtension`). False if the page can't be downloaded or has no text, and nothing changes.
    func addArticle(to bookmark: Bookmark, html: String? = nil) async -> Bool {
        guard !bookmark.hasArticle, let url = URL(string: bookmark.address) else { return false }
        let page = await fetch(bookmark.address, url: url, html: html, withCover: false)
        guard page.failure == nil, !page.article.markdown.isEmpty else { return false }
        if isKnown(bookmark) {
            guard
                (try? store.addArticle(id: bookmark.id, article: page.article.markdown, images: page.images.downloaded))
                    != nil
            else { return false }
        } else if save(page, title: bookmark.title, keepsArticle: true) == nil {
            return false
        }
        reload()
        return true
    }

    private func isKnown(_ bookmark: Bookmark) -> Bool { bookmarks.contains { $0.id == bookmark.id } }

    /// Takes the Article, with its images, off the Bookmark, which closes its Reader.
    func dropArticle(id: String) {
        for window in windows.allObjects where window.openID == id { window.openID = nil }
        _ = try? store.dropArticle(id: id)
        reload()
    }

    /// The Markdown of the Bookmark's Article; nil if it has none.
    func article(of bookmark: Bookmark) -> String? {
        bookmark.hasArticle ? try? store.readArticle(id: bookmark.id) : nil
    }

    /// The Article Text of the Bookmark's Article, which the Reader shows; nil if it has none.
    func articleText(of bookmark: Bookmark) -> ArticleText? {
        article(of: bookmark).map { ArticleText.new(article: $0) }
    }

    /// The image `name` of the Bookmark's Article, nil if it can't be read.
    func image(_ name: String, of id: String) -> Data? {
        try? store.readImage(id: id, name: name)
    }

    /// Keeps `offset` (UTF-16, into the Article Text `text`) as where the Bookmark was left; it is
    /// stored as an Article offset. Only that Bookmark is updated in place: Reading Progress changes
    /// no Tag or order, so nothing is reloaded.
    func saveProgress(id: String, offset: Int, of text: ArticleText) {
        let offset = text.articleOffset(textOffset: UInt64(max(0, offset)))
        guard let saved = try? store.saveProgress(id: id, offset: offset) else { return }
        func updated(_ bookmark: Bookmark) -> Bookmark { bookmark.id == id ? saved : bookmark }
        bookmarks = bookmarks.map(updated)
        tagged = tagged.mapValues { $0.map(updated) }
    }

    /// The Markup of the Bookmark's Article, in offsets of the Article Text `text`; empty if it has none.
    /// A Highlight that ends inside a link's address ends at the link's text.
    func markup(of id: String, in text: ArticleText) -> ArticleMarkup {
        guard var markup = try? store.markup(id: id) else { return ArticleMarkup(highlights: [], pageComments: []) }
        for i in markup.highlights.indices {
            markup.highlights[i].start = text.textOffset(articleOffset: markup.highlights[i].start)
            markup.highlights[i].end = text.textOffset(articleOffset: markup.highlights[i].end)
        }
        for i in markup.pageComments.indices {
            markup.pageComments[i].offset = text.textOffset(articleOffset: markup.pageComments[i].offset)
        }
        return markup
    }

    /// Highlights the UTF-16 `range` of the Article Text `text` in `color`, quoting the Article's own
    /// text; nil if the core refuses it, as for an empty range.
    func highlight(_ range: NSRange, of text: ArticleText, in id: String, color: ArticleColor) -> ArticleHighlight? {
        let (start, end) = (UInt64(range.location), UInt64(range.upperBound))
        let article = text.articleRange(start: start, end: end)
        return try? store.addHighlight(
            id: id, start: article.start, end: article.end, quotedText: text.quote(start: start, end: end),
            color: color, created: Self.now)
    }

    func setColor(_ color: ArticleColor, ofHighlight highlight: String, in id: String) {
        try? store.setHighlightColor(id: id, highlight: highlight, color: color)
    }

    /// Empty `comment` deletes the Comment.
    func setComment(_ comment: String, ofHighlight highlight: String, in id: String) {
        try? store.setHighlightComment(id: id, highlight: highlight, comment: comment)
    }

    func removeHighlight(_ highlight: String, in id: String) {
        try? store.removeHighlight(id: id, highlight: highlight)
    }

    /// A Comment on the spot at UTF-16 `offset` of the Article Text `text`, without text until
    /// `setText` gives it some.
    func commentSpot(at offset: Int, of text: ArticleText, in id: String) -> ArticleComment? {
        try? store.addPageComment(
            id: id, offset: text.articleOffset(textOffset: UInt64(max(0, offset))), created: Self.now)
    }

    /// Empty `text` deletes the Comment.
    func setText(_ text: String, ofComment comment: String, in id: String) {
        try? store.setPageCommentText(id: id, comment: comment, text: text)
    }

    func removeComment(_ comment: String, in id: String) {
        try? store.removePageComment(id: id, comment: comment)
    }

    private static var now: UInt64 { UInt64(Date().timeIntervalSince1970 * 1000) }

    /// Sync wrote or deleted Bookmarks here: lists them again, and closes what it Deleted or
    /// Dropped the Article of.
    func syncDidChange() {
        covers.removeAllObjects()
        reload()
        for window in windows.allObjects { window.closeIfGone() }
    }

    /// Deletes the Bookmark with its Cover, Article and images.
    func delete(id: String) {
        for window in windows.allObjects { window.close(id: id) }
        try? store.delete(id: id)
        covers.removeObject(forKey: id as NSString)
        reload()
    }

    /// The Cover of the Bookmark, at most 240 px wide so that a list of them stays light; nil if it
    /// has none or its bytes can't be read. Read and decoded off the main thread, unless seen lately.
    func cover(of bookmark: Bookmark) async -> CGImage? {
        guard bookmark.cover != nil else { return nil }
        let key = bookmark.id as NSString
        if let known = covers.object(forKey: key) { return known }
        let store = store
        let id = bookmark.id
        guard let image = await Task.detached(operation: { Self.decodeCover(store: store, id: id) }).value
        else { return nil }
        covers.setObject(image, forKey: key, cost: image.bytesPerRow * image.height)
        return image
    }

    private nonisolated static func decodeCover(store: BookmarkStore, id: String) -> CGImage? {
        guard let data = try? store.readCover(id: id),
            let source = CGImageSourceCreateWithData(data as CFData, nil)
        else { return nil }
        let options: [CFString: Any] = [
            kCGImageSourceCreateThumbnailFromImageAlways: true, kCGImageSourceCreateThumbnailWithTransform: true,
            kCGImageSourceThumbnailMaxPixelSize: 240,
        ]
        return CGImageSourceCreateThumbnailAtIndex(source, 0, options as CFDictionary)
    }

    private func reload() {
        bookmarks = (try? store.bookmarks()) ?? []
        tagsInUse = (try? store.tagsInUse()) ?? []
        tagged = [:]
    }
}

extension Bookmark: Identifiable {}
