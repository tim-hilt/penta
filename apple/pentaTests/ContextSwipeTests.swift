import CoreGraphics
import Testing

@testable import penta

@Suite struct ContextSwipeTests {
    @Test func theQueryCrossesAtTheThresholdBothWays() {
        let before = ContextSwipe.distance - 1
        #expect(!ContextSwipe.completes(translation: before, velocity: 0), "short of it")
        #expect(ContextSwipe.completes(translation: ContextSwipe.distance, velocity: 0), "crossed on")
        #expect(!ContextSwipe.completes(translation: 30, velocity: ContextSwipe.speed - 1))
        #expect(ContextSwipe.completes(translation: 30, velocity: ContextSwipe.speed))
    }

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

    private func starts(
        _ start: ContextSwipe.Start, _ context: AppContext, pushed: Bool = false, onRow: Bool = false,
        rowOpen: Bool = false
    ) -> Bool {
        ContextSwipe.starts(from: start, in: context, isPushed: pushed, isOnRow: onRow, isRowOpen: rowOpen)
    }

    @Test func aRowShowingItsSwipeActionsKeepsSwipesFromTheMiddleButNotFromAnEdge() {
        for context in AppContext.allCases {
            #expect(!starts(.middle, context, rowOpen: true), "\(context)")
            #expect(starts(.leadingEdge, context, onRow: true, rowOpen: true), "\(context)")
            #expect(starts(.trailingEdge, context, onRow: true, rowOpen: true), "\(context)")
        }
        #expect(starts(.trailingEdge, .tasks, pushed: true, onRow: true, rowOpen: true), "an open Filter")
    }

    @Test func fromTheMiddleRowsKeepTheirSwipeActionsExceptInTheGalleries() {
        for context in AppContext.allCases {
            #expect(starts(.middle, context), "\(context) off a row")
            #expect(starts(.middle, context, onRow: true) == (context == .drawings || context == .books))
        }
    }

    @Test func fromTheMiddleNothingStartsOnAPushedScreen() {
        for context in AppContext.allCases { #expect(!starts(.middle, context, pushed: true)) }
    }

    @Test func fromAnEdgeFirstScreensStartEvenOnRows() {
        for context in AppContext.allCases {
            for edge in [ContextSwipe.Start.leadingEdge, .trailingEdge] {
                #expect(starts(edge, context, onRow: true), "\(edge) in \(context)")
                #expect(starts(edge, context), "\(edge) in \(context)")
            }
        }
    }

    @Test func theLeftEdgeNeverStartsOnAPushedScreenSoBackWins() {
        for context in AppContext.allCases {
            #expect(!starts(.leadingEdge, context, pushed: true))
            #expect(!starts(.leadingEdge, context, pushed: true, onRow: true))
        }
    }

    @Test func theRightEdgeStartsOnAnOpenFilterButNotAnOpenNoteOrArticle() {
        #expect(starts(.trailingEdge, .tasks, pushed: true, onRow: true))
        #expect(starts(.trailingEdge, .tasks, pushed: true))
        for context in [AppContext.notes, .drawings, .bookmarks, .books] {
            #expect(!starts(.trailingEdge, context, pushed: true), "\(context)")
        }
    }

    @Test func theNeighboursFollowTheTabsAndStopAtTheEnds() {
        #expect(AppContext.tasks.neighbour(1) == .notes)
        #expect(AppContext.notes.neighbour(-1) == .tasks)
        #expect(AppContext.tasks.neighbour(-1) == nil)
        #expect(AppContext.books.neighbour(1) == nil)
    }

    @Test func aTrackpadSwipeGoesToTheNeighbourAndStopsAtTheEnds() {
        #expect(ContextSwipe.target(swipeDeltaX: -1, from: .notes, isPushed: false) == .drawings)
        #expect(ContextSwipe.target(swipeDeltaX: 1, from: .notes, isPushed: false) == .tasks)
        #expect(ContextSwipe.target(swipeDeltaX: 1, from: .tasks, isPushed: false) == nil)
        #expect(ContextSwipe.target(swipeDeltaX: -1, from: .books, isPushed: false) == nil)
        #expect(ContextSwipe.target(swipeDeltaX: 0, from: .notes, isPushed: false) == nil, "vertical")
    }

    @Test func twoFingersSwipeWhenTheyScrollFarAndMostlyAcross() {
        #expect(ContextSwipe.swipes(scrolled: CGSize(width: 100, height: 10)))
        #expect(ContextSwipe.swipes(scrolled: CGSize(width: -100, height: -10)))
        #expect(!ContextSwipe.swipes(scrolled: CGSize(width: 40, height: 0)), "too short")
        #expect(!ContextSwipe.swipes(scrolled: CGSize(width: 100, height: 80)), "diagonal")
    }

    @Test func aTrackpadSwipeOnAFilterLeavesItToTheSystem() {
        #expect(ContextSwipe.target(swipeDeltaX: -1, from: .tasks, isPushed: true) == nil)
        #expect(ContextSwipe.target(swipeDeltaX: 1, from: .tasks, isPushed: true) == nil)
    }

    @Test func reduceMotionCrossFadesInsteadOfSliding() {
        #expect(ContextSwipe.transition(reduceMotion: true) == .crossFade)
        #expect(ContextSwipe.transition(reduceMotion: false) == .slide)
    }
}
