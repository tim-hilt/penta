import CoreGraphics
import Testing

@testable import pkm

@Suite struct ContextSwipeTests {
    @Test func progressFollowsTheFingerAcrossTheWidth() {
        #expect(ContextSwipe.progress(translation: 100, width: 400) == 0.25)
    }

    @Test func progressIsClampedAndSafeAtZeroWidth() {
        #expect(ContextSwipe.progress(translation: -50, width: 400) == 0, "back past the start")
        #expect(ContextSwipe.progress(translation: 900, width: 400) == 1)
        #expect(ContextSwipe.progress(translation: 100, width: 0) == 0)
    }

    @Test func aFarDragCompletes() {
        #expect(ContextSwipe.completes(translation: 120, velocity: 0))
    }

    @Test func aShortSlowDragCancels() {
        #expect(!ContextSwipe.completes(translation: 30, velocity: 100))
    }

    @Test func aShortFlickCompletes() {
        #expect(ContextSwipe.completes(translation: 30, velocity: 900))
    }

    @Test func aFlickBackAgainstTheDragCancels() {
        #expect(!ContextSwipe.completes(translation: 120, velocity: -900))
    }

    @Test func reversingToTheStartCancelsEvenWithAFlickOn() {
        #expect(!ContextSwipe.completes(translation: -20, velocity: 900))
    }

    @Test func onlyAMostlyHorizontalMoveStartsTheSwipe() {
        #expect(ContextSwipe.starts(velocity: CGSize(width: -300, height: 50)))
        #expect(!ContextSwipe.starts(velocity: CGSize(width: -300, height: 250)))
    }

    @Test func theScreenResistsPastTheEndsAThirdOfTheWay() {
        #expect(ContextSwipe.resisted(120) == 40)
    }

    @Test func rowsKeepTheirSwipeActionsExceptInTheGalleries() {
        #expect(!ContextSwipe.startsOnRows(in: .notes))
        #expect(ContextSwipe.startsOnRows(in: .drawings))
        #expect(ContextSwipe.startsOnRows(in: .books))
    }

    @Test func theNeighboursFollowTheTabsAndStopAtTheEnds() {
        #expect(AppContext.tasks.neighbour(1) == .notes)
        #expect(AppContext.notes.neighbour(-1) == .tasks)
        #expect(AppContext.tasks.neighbour(-1) == nil)
        #expect(AppContext.books.neighbour(1) == nil)
    }

    @Test func reduceMotionCrossFadesInsteadOfSliding() {
        #expect(ContextSwipe.transition(reduceMotion: true) == .crossFade)
        #expect(ContextSwipe.transition(reduceMotion: false) == .slide)
    }
}
