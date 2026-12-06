import Testing

@testable import penta

@Suite struct PullDownTests {
    private let past = PullDown.threshold + 1

    /// A drag that began with the list at its top.
    private func touchedAtTop() -> PullDown {
        var pull = PullDown()
        pull.touched()
        return pull
    }

    @Test func opensOnReleaseAfterPassingTheThreshold() {
        var pull = touchedAtTop()
        let crossed = pull.scrolled(by: past)
        #expect(crossed)
        #expect(pull.released())
    }

    @Test func doesNotOpenOnReleaseBeforeTheThreshold() {
        var pull = touchedAtTop()
        let crossed = pull.scrolled(by: PullDown.threshold - 1)
        #expect(!crossed)
        #expect(!pull.released())
    }

    @Test func scrollingBackAboveTheThresholdCancelsIt() {
        var pull = touchedAtTop()
        _ = pull.scrolled(by: past)
        _ = pull.scrolled(by: 10)
        #expect(!pull.released())
    }

    @Test func aDragThatBeganDownTheListOnlyScrollsEvenPastTheTop() {
        var pull = PullDown()
        _ = pull.scrolled(by: -500)
        pull.touched()
        let crossed = pull.scrolled(by: past)
        #expect(!crossed, "no tick")
        #expect(!pull.released())
    }

    @Test func tickOnlyWhenTheThresholdIsCrossed() {
        var pull = touchedAtTop()
        let first = pull.scrolled(by: past)
        let second = pull.scrolled(by: past + 20)
        #expect(first)
        #expect(!second)
    }
}
