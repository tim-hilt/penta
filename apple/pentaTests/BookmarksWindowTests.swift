import Foundation
import Testing

@testable import penta

/// What a Window shows of Bookmarks, over the shared `BookmarksModel`.
@MainActor @Suite struct BookmarksWindowTests {
    let root = FileManager.default.temporaryDirectory
        .appending(path: UUID().uuidString, directoryHint: .isDirectory)

    func openModel() throws -> BookmarksModel {
        BookmarksModel(
            store: try BookmarkStore.open(root: root.appending(path: "Bookmarks").path),
            download: { _ in throw URLError(.notConnectedToInternet) })
    }

    /// Saves the page at `address`, which can't be downloaded, so that its Address is its Title.
    @discardableResult
    func save(_ address: String, in model: BookmarksModel) async throws -> Bookmark {
        guard case .draft(let draft) = await model.prepare(address) else { throw URLError(.badURL) }
        return try #require(model.save(draft, title: "", keepsArticle: false))
    }

    @Test func twoWindowsKeepTheirOwnTagFilterOpenBookmarkAndDetails() async throws {
        let model = try openModel()
        let (first, second) = (BookmarksWindow(over: model), BookmarksWindow(over: model))
        let a = try await save("https://example.com/a", in: model)
        let b = try await save("https://example.com/b", in: model)
        model.setTags(["work"], of: a.id)

        first.tagFilter = "work"
        first.openID = a.id
        second.detailsID = b.id

        #expect(first.shown.map(\.id) == [a.id] && second.shown.count == 2)
        #expect(first.detailsID == nil && second.openID == nil && second.tagFilter == nil)
        #expect(first.pushedPath == [a.id] && second.pushedPath.isEmpty)
    }

    @Test func aBookmarkSavedThroughOneWindowShowsInTheOthersList() async throws {
        let model = try openModel()
        let (first, second) = (BookmarksWindow(over: model), BookmarksWindow(over: model))
        let a = try await save("https://example.com/a", in: model)
        model.setTags(["work"], of: a.id)
        second.tagFilter = "work"
        #expect(first.shown.map(\.id) == [a.id] && second.shown.map(\.id) == [a.id])

        let b = try await save("https://example.com/b", in: model)
        model.setTags(["work"], of: b.id)
        #expect(Set(second.shown.map(\.id)) == [a.id, b.id] && first.shown.count == 2)
    }

    @Test func deletingTheBookmarkClosesItInEveryWindow() async throws {
        let model = try openModel()
        let (first, second) = (BookmarksWindow(over: model), BookmarksWindow(over: model))
        let a = try await save("https://example.com/a", in: model)
        first.openID = a.id
        second.detailsID = a.id
        model.delete(id: a.id)
        #expect(first.pushedPath.isEmpty && second.detailsID == nil)
    }

    @Test func aDeletedTagLeavesTheNarrowingOfTheWindowsThatHadIt() async throws {
        let model = try openModel()
        let (narrowed, other) = (BookmarksWindow(over: model), BookmarksWindow(over: model))
        let a = try await save("https://example.com/a", in: model)
        let b = try await save("https://example.com/b", in: model)
        model.setTags(["work"], of: a.id)
        model.setTags(["home"], of: b.id)
        #expect(model.tagsInUse == ["home", "work"])
        narrowed.tagFilter = "work"
        other.tagFilter = "home"
        #expect(narrowed.shown.map(\.id) == [a.id])
        model.removeTagEverywhere("work")
        #expect(narrowed.tagFilter == nil && narrowed.shown.count == 2 && other.tagFilter == "home")
        #expect(model.tagsInUse == ["home"])
    }

    @Test func aRenamedTagIsFollowedByTheWindowsNarrowedToIt() async throws {
        let model = try openModel()
        let (narrowed, other) = (BookmarksWindow(over: model), BookmarksWindow(over: model))
        let a = try await save("https://example.com/a", in: model)
        model.setTags(["wrok"], of: a.id)
        narrowed.tagFilter = "wrok"
        model.setTags(["work"], of: a.id)  // what renaming does to the files
        model.tagRenamed(from: "wrok", to: "work")
        #expect(narrowed.tagFilter == "work" && narrowed.shown.map(\.id) == [a.id] && other.tagFilter == nil)
    }

    @Test func aLinkShowsTheDetailsOfABookmarkAndAMissingOneShowsNone() async throws {
        let model = try openModel()
        let window = BookmarksWindow(over: model)
        let a = try await save("https://example.com/a", in: model)
        window.openID = a.id
        window.openLinked(id: a.id)
        #expect(window.detailsID == a.id && window.openID == nil)
        window.openLinked(id: "missing")
        #expect(window.detailsID == nil && window.openID == nil)
    }
}
