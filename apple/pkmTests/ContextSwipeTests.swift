import CoreGraphics
import Testing

@testable import pkm

@Suite struct ContextSwipeTests {
    @Test func aSwipeToTheLeftGoesToTheNextContext() {
        #expect(ContextSwipe.step(translation: CGSize(width: -120, height: 10), velocity: .zero) == 1)
    }

    @Test func aSwipeToTheRightGoesToThePreviousContext() {
        #expect(ContextSwipe.step(translation: CGSize(width: 120, height: -10), velocity: .zero) == -1)
    }

    @Test func aShortSlowDragGoesNowhere() {
        #expect(
            ContextSwipe.step(translation: CGSize(width: -30, height: 0), velocity: CGSize(width: -100, height: 0))
                == nil)
    }

    @Test func aShortFlickGoesOn() {
        #expect(
            ContextSwipe.step(translation: CGSize(width: -30, height: 0), velocity: CGSize(width: -900, height: 0)) == 1
        )
    }

    @Test func aFlickBackAgainstTheDragGoesNowhere() {
        #expect(
            ContextSwipe.step(translation: CGSize(width: -120, height: 0), velocity: CGSize(width: 900, height: 0))
                == nil)
    }

    @Test func aMostlyVerticalDragGoesNowhere() {
        #expect(ContextSwipe.step(translation: CGSize(width: -120, height: 150), velocity: .zero) == nil)
    }

    @Test func onlyAMostlyHorizontalMoveStartsTheSwipe() {
        #expect(ContextSwipe.starts(velocity: CGSize(width: -300, height: 50)))
        #expect(!ContextSwipe.starts(velocity: CGSize(width: -300, height: 250)))
    }

    @Test func theScreenFollowsTheFingerTowardsANeighbour() {
        #expect(ContextSwipe.offset(following: -120, hasNeighbour: true) == -120)
    }

    @Test func theScreenResistsWhereNoNeighbourIs() {
        #expect(ContextSwipe.offset(following: 120, hasNeighbour: false) == 40)
    }

    @Test func theNeighboursFollowTheTabsAndStopAtTheEnds() {
        #expect(AppContext.tasks.neighbour(1) == .notes)
        #expect(AppContext.notes.neighbour(-1) == .tasks)
        #expect(AppContext.tasks.neighbour(-1) == nil)
        #expect(AppContext.books.neighbour(1) == nil)
    }
}
