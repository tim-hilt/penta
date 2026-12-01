import Testing

@testable import pkm

@Suite struct PullDownTests {
    private let past = PullDown.threshold + 1

    @Test func opensOnReleaseAfterPassingTheThreshold() {
        var pull = PullDown()
        let crossed = pull.scrolled(by: past)
        #expect(crossed)
        #expect(pull.released())
    }

    @Test func doesNotOpenOnReleaseBeforeTheThreshold() {
        var pull = PullDown()
        let crossed = pull.scrolled(by: PullDown.threshold - 1)
        #expect(!crossed)
        #expect(!pull.released())
    }

    @Test func scrollingBackAboveTheThresholdCancelsIt() {
        var pull = PullDown()
        _ = pull.scrolled(by: past)
        _ = pull.scrolled(by: 10)
        #expect(!pull.released())
    }

    @Test func aListScrolledDownIsNeverPulled() {
        var pull = PullDown()
        _ = pull.scrolled(by: -500)
        #expect(!pull.released())
    }

    @Test func tickOnlyWhenTheThresholdIsCrossed() {
        var pull = PullDown()
        let first = pull.scrolled(by: past)
        let second = pull.scrolled(by: past + 20)
        #expect(first)
        #expect(!second)
    }
}
