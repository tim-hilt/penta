import Foundation
import Testing

@testable import penta

@Suite struct RecentItemsTests {
    let recent = RecentItems(defaults: UserDefaults(suiteName: UUID().uuidString)!)

    @Test func itStartsEmpty() {
        #expect(recent.items.isEmpty)
    }

    @Test func theNewestItemComesFirstAndAnItemOpenedAgainMovesUp() {
        recent.record(.notes, id: "a")
        recent.record(.tasks, id: "b")
        recent.record(.notes, id: "a")
        #expect(recent.items.map(\.id) == ["a", "b"])
        #expect(recent.items.map(\.context) == [.notes, .tasks])
    }

    @Test func onlyTheLastFewAreKept() {
        for id in 0..<(RecentItems.limit + 3) { recent.record(.books, id: "\(id)") }
        #expect(recent.items.count == RecentItems.limit)
        #expect(recent.items.first?.id == "\(RecentItems.limit + 2)")
    }
}
