import Testing

@testable import penta

@Suite struct SaveStageTests {
    private static let bookmark = Bookmark(
        id: "b", address: "https://example.com/a", title: "A", site: "", cover: nil, excerpt: "", author: "",
        published: "", saved: "", hasArticle: false, tags: [], progress: nil)

    private static func draft(readsLikeArticle: Bool) -> SaveDraft {
        SaveDraft(
            address: "https://example.com/a",
            details: Details(title: "A", site: "", cover: nil, excerpt: "", author: "", published: ""),
            images: [:], article: Article(markdown: "text", readsLikeArticle: readsLikeArticle, images: []),
            failure: nil)
    }

    @Test func anInvalidAddressStaysOnTheAddress() {
        let next = SaveStage.after(.invalid, reportsExisting: false)
        #expect(next == .stage(.address(invalid: true)))
    }

    @Test func aDraftIsShownAndKeepsTheArticleOnlyWhenItReadsLikeOne() {
        let article = Self.draft(readsLikeArticle: true)
        let plain = Self.draft(readsLikeArticle: false)
        #expect(
            SaveStage.after(.draft(article), reportsExisting: false) == .stage(.draft(article)))
        #expect(article.keepsArticleAtFirst)
        #expect(!plain.keepsArticleAtFirst)
    }

    @Test func anExistingBookmarkIsShownWhenNobodyIsToldOfIt() {
        let next = SaveStage.after(.existing(Self.bookmark), reportsExisting: false)
        #expect(next == .stage(.saved(Self.bookmark, addingFailed: false)))
    }

    @Test func anExistingBookmarkIsHandedOverWhenSomeoneIsToldOfIt() {
        let next = SaveStage.after(.existing(Self.bookmark), reportsExisting: true)
        #expect(next == .found(Self.bookmark))
    }

    @Test func addingAnArticleWorksOnTheBookmarkAndThenHasIt() {
        let saved = SaveStage.saved(Self.bookmark, addingFailed: true)
        let working = saved.addingArticle()
        #expect(working == .working(progress: nil, adding: Self.bookmark))
        guard case .saved(let done, let failed) = working.afterAddingArticle(succeeded: true) else {
            Issue.record("not saved")
            return
        }
        #expect(done.hasArticle && done.id == "b" && !failed)
    }

    @Test func aFailedAddingKeepsTheBookmarkAndSaysSo() {
        let working = SaveStage.saved(Self.bookmark, addingFailed: false).addingArticle()
        #expect(working.afterAddingArticle(succeeded: false) == .saved(Self.bookmark, addingFailed: true))
    }

    @Test func onlyWorkingIsWorking() {
        #expect(SaveStage.working(progress: 0.5).isWorking)
        #expect(!SaveStage.address(invalid: false).isWorking)
        #expect(!SaveStage.saved(Self.bookmark, addingFailed: false).isWorking)
    }

    @Test func theAddressIsSettledOnceItsPageIsKnown() {
        #expect(!SaveStage.address(invalid: true).isPastAddress)
        #expect(!SaveStage.working(progress: 0.5).isPastAddress)
        #expect(SaveStage.working(progress: nil, adding: Self.bookmark).isPastAddress)
        #expect(SaveStage.draft(Self.draft(readsLikeArticle: false)).isPastAddress)
        #expect(SaveStage.saved(Self.bookmark, addingFailed: false).isPastAddress)
    }
}
