#if os(iOS)
    import Testing
    import UIKit

    @testable import penta

    /// Swipes on an iPhone, played into the app's window as touches: which Context, screen and
    /// row action a gesture leaves.
    @MainActor
    @Suite(.enabled(if: UIDevice.current.userInterfaceIdiom == .phone, "its app-owned tabs are the iPhone's"))
    struct GestureHarnessTests {
        @Test func aSwipeMidScreenOffTheRowsSwitchesContext() async throws {
            let harness = try GestureHarness(showing: .notes)
            try await harness.swipe(from: harness.point(x: 0.8, y: 0.75), to: harness.point(x: 0.2, y: 0.75))
            #expect(harness.outcome == .init(context: .drawings, isFirstScreen: true, revealedAction: nil))
        }

        @Test func swipesInARowGoOnAndBackAContextEach() async throws {
            let harness = try GestureHarness(showing: .notes)
            let (left, right) = (harness.point(x: 0.2, y: 0.75), harness.point(x: 0.8, y: 0.75))
            for (start, end, context) in [
                (right, left, AppContext.drawings), (right, left, .bookmarks), (left, right, .drawings),
                (left, right, .notes), (left, right, .tasks),
            ] {
                try await harness.swipe(from: start, to: end)
                #expect(harness.outcome == .init(context: context, isFirstScreen: true, revealedAction: nil))
            }
        }

        @Test func aShortSlowDragStays() async throws {
            let harness = try GestureHarness(showing: .notes)
            try await harness.swipe(
                from: harness.point(x: 0.5, y: 0.75), to: harness.point(x: 0.4, y: 0.75), over: .milliseconds(600))
            #expect(harness.outcome == .init(context: .notes, isFirstScreen: true, revealedAction: nil))
        }

        @Test func switchingTabsAndBackKeepsThePushedNote() async throws {
            let harness = try GestureHarness(showing: .notes, opensNote: true)
            for context in [AppContext.tasks, .notes] {
                harness.navigation.selected = context
                try await harness.settle()
            }
            #expect(harness.outcome == .init(context: .notes, isFirstScreen: false, revealedAction: nil))
            #expect(harness.tabs.selectedIndex == 1)
        }

        @Test func aSwipeMidRowInNotesRevealsDelete() async throws {
            let harness = try GestureHarness(showing: .notes)
            try await harness.swipe(from: harness.point(x: 0.9, y: 0.2), to: harness.point(x: 0.5, y: 0.2))
            #expect(harness.outcome == .init(context: .notes, isFirstScreen: true, revealedAction: "Delete"))
        }

        /// Notes with its first row swiped half open.
        private func halfOpenRow() async throws -> GestureHarness {
            let harness = try GestureHarness(showing: .notes)
            try await harness.swipe(from: harness.point(x: 0.9, y: 0.2), to: harness.point(x: 0.6, y: 0.2))
            #expect(harness.outcome.revealedAction == "Delete")
            return harness
        }

        /// On the row, on its revealed button.
        @Test(arguments: [0.5, 0.9]) func aSwipeOnAHalfOpenRowGoesOnWithItNotToTheNextContext(
            start: CGFloat
        ) async throws {
            let harness = try await halfOpenRow()
            try await harness.swipe(from: harness.point(x: start, y: 0.2), to: harness.point(x: start - 0.4, y: 0.2))
            #expect(harness.outcome.context == .notes)
        }

        /// As the back swipe does on a pushed screen.
        @Test func anEdgeSwipeOnAHalfOpenRowStillSwitchesContext() async throws {
            let harness = try await halfOpenRow()
            let width = harness.window.bounds.width
            let y = harness.point(x: 0, y: 0.2).y
            try await harness.swipe(from: CGPoint(x: width - 4, y: y), to: CGPoint(x: 4, y: y))
            #expect(harness.outcome.context == .drawings)
        }

        @Test func aSwipeBackOnAHalfOpenRowClosesIt() async throws {
            let harness = try await halfOpenRow()
            try await harness.swipe(from: harness.point(x: 0.4, y: 0.2), to: harness.point(x: 0.8, y: 0.2))
            #expect(harness.outcome == .init(context: .notes, isFirstScreen: true, revealedAction: nil))
        }

        @Test func aSwipeOffTheRowsWhileOneIsOpenClosesItAndStays() async throws {
            let harness = try await halfOpenRow()
            try await harness.swipe(from: harness.point(x: 0.8, y: 0.75), to: harness.point(x: 0.2, y: 0.75))
            #expect(harness.outcome == .init(context: .notes, isFirstScreen: true, revealedAction: nil))
        }

        @Test func aSwipeFromTheLeftEdgeOnAFilterGoesBack() async throws {
            let harness = try GestureHarness(showing: .tasks, opensFilter: true)
            #expect(!harness.outcome.isFirstScreen)
            try await harness.swipe(from: harness.point(x: 0.005, y: 0.5), to: harness.point(x: 0.7, y: 0.5))
            #expect(harness.outcome == .init(context: .tasks, isFirstScreen: true, revealedAction: nil))
        }

        /// The spec's table of first screens, as (Context, left edge goes to, right edge goes to).
        nonisolated static let edges: [(AppContext, AppContext, AppContext)] = [
            (.tasks, .tasks, .notes), (.notes, .tasks, .drawings), (.drawings, .notes, .bookmarks),
            (.bookmarks, .drawings, .books), (.books, .bookmarks, .books),
        ]

        @Test(arguments: edges, [true, false]) func anEdgeSwipeSwitchesContextOnAndOffTheRows(
            edges: (AppContext, AppContext, AppContext), onRow: Bool
        ) async throws {
            let (context, left, right) = edges
            for (isLeft, target) in [(true, left), (false, right)] {
                let harness = try GestureHarness(showing: context)
                let width = harness.window.bounds.width
                let x = isLeft ? 4 : width - 4
                guard let y = harness.height(onRow: onRow) else {
                    #expect(context == .drawings || context == .books, "only the galleries have no rows")
                    return
                }
                let start = CGPoint(x: x, y: y)
                try await harness.swipe(from: start, to: CGPoint(x: width - x, y: y))
                #expect(harness.outcome == .init(context: target, isFirstScreen: true, revealedAction: nil))
            }
        }

        @Test(arguments: [(0.3, AppContext.drawings), (0.9, .notes)])
        func anEdgeSwipeDuringAHitchCountsFromWhereTheFingerWentDown(end: CGFloat, target: AppContext) async throws {
            let harness = try GestureHarness(showing: .notes)
            try await harness.swipeFromRightEdgeDuringAHitch(to: harness.point(x: end, y: 0.2))
            #expect(harness.outcome == .init(context: target, isFirstScreen: true, revealedAction: nil))
        }

        @Test func anEdgeSwipeAwayFromItsEdgeDoesNothing() async throws {
            let harness = try GestureHarness(showing: .notes)
            let y = harness.point(x: 0, y: 0.75).y
            // Rightwards from the right edge.
            let x = harness.window.bounds.width - 15
            try await harness.swipe(from: CGPoint(x: x, y: y), to: CGPoint(x: x + 10, y: y))
            #expect(harness.outcome == .init(context: .notes, isFirstScreen: true, revealedAction: nil))
        }

        @Test func anEdgeSwipeThatTurnsVerticalSwitchesNothing() async throws {
            let harness = try GestureHarness(showing: .notes)
            let width = harness.window.bounds.width
            try await harness.swipe(from: CGPoint(x: width - 4, y: 600), to: CGPoint(x: width - 30, y: 200))
            #expect(harness.outcome == .init(context: .notes, isFirstScreen: true, revealedAction: nil))
        }

        // MARK: An open Filter

        @Test func theRightEdgeOnAnOpenFilterSwitchesToNotes() async throws {
            let harness = try GestureHarness(showing: .tasks, opensFilter: true)
            let width = harness.window.bounds.width
            let y = harness.belowFilterRows
            try await harness.swipe(from: CGPoint(x: width - 4, y: y), to: CGPoint(x: 4, y: y))
            #expect(harness.outcome == .init(context: .notes, isFirstScreen: true, revealedAction: nil))
        }

        @Test func theLeftEdgeOnAnOpenFilterGoesBackToTheFiltersList() async throws {
            let harness = try GestureHarness(showing: .tasks, opensFilter: true)
            let width = harness.window.bounds.width
            let y = harness.point(x: 0, y: 0.75).y
            try await harness.swipe(from: CGPoint(x: 4, y: y), to: CGPoint(x: width - 4, y: y))
            #expect(harness.outcome == .init(context: .tasks, isFirstScreen: true, revealedAction: nil))
        }

        @Test func aSwipeRightOffTheRowsOnAnOpenFilterGoesBack() async throws {
            let harness = try GestureHarness(showing: .tasks, opensFilter: true)
            let y = harness.belowFilterRows
            let width = harness.window.bounds.width
            try await harness.swipe(from: CGPoint(x: width * 0.3, y: y), to: CGPoint(x: width * 0.9, y: y))
            #expect(harness.outcome == .init(context: .tasks, isFirstScreen: true, revealedAction: nil))
        }

        @Test func theLeftEdgeInNotesBringsBackTheOpenFilter() async throws {
            let harness = try GestureHarness(showing: .tasks, opensFilter: true)
            let width = harness.window.bounds.width
            let y = harness.belowFilterRows
            try await harness.swipe(from: CGPoint(x: width - 4, y: y), to: CGPoint(x: 4, y: y))
            let back = harness.window.bounds.midY
            try await harness.swipe(from: CGPoint(x: 4, y: back), to: CGPoint(x: width - 4, y: back))
            #expect(harness.outcome == .init(context: .tasks, isFirstScreen: false, revealedAction: nil))
        }

        @Test func theRightEdgeOnAnOpenNoteDoesNothing() async throws {
            let harness = try GestureHarness(showing: .notes, opensNote: true)
            let width = harness.window.bounds.width
            let y = harness.window.bounds.midY
            try await harness.swipe(from: CGPoint(x: width - 4, y: y), to: CGPoint(x: 4, y: y))
            #expect(harness.outcome == .init(context: .notes, isFirstScreen: false, revealedAction: nil))
        }

        // MARK: An open Drawing or Book

        /// Drags a finger from the left edge `distance` points across the middle of the window.
        private func dragFromLeftEdge(_ harness: GestureHarness, by distance: CGFloat) async throws {
            let y = harness.window.bounds.midY
            try await harness.swipe(from: CGPoint(x: 4, y: y), to: CGPoint(x: 4 + distance, y: y))
        }

        @Test func theLeftEdgeOnAnOpenDrawingGoesBackToTheGallery() async throws {
            let harness = try GestureHarness(showing: .drawings)
            try await harness.openDrawing()
            #expect(harness.outcome.isItemOpen)
            try await dragFromLeftEdge(harness, by: harness.window.bounds.width * 0.7)
            #expect(harness.outcome == .init(context: .drawings, isFirstScreen: true, isItemOpen: false))
        }

        @Test func aShortDragFromTheLeftEdgeKeepsTheDrawingOpen() async throws {
            let harness = try GestureHarness(showing: .drawings)
            try await harness.openDrawing()
            try await harness.swipe(
                from: CGPoint(x: 4, y: harness.window.bounds.midY),
                to: CGPoint(x: 40, y: harness.window.bounds.midY), over: .milliseconds(600))
            #expect(harness.outcome.isItemOpen)
            #expect(!harness.showsContexts, "hidden again once it springs back")
        }

        @Test func theGalleryShowsUnderADrawingDraggedFromTheLeftEdge() async throws {
            let harness = try GestureHarness(showing: .drawings)
            try await harness.openDrawing()
            #expect(!harness.showsContexts)
            let y = harness.window.bounds.midY
            try await harness.drag(from: CGPoint(x: 4, y: y), to: CGPoint(x: 150, y: y))
            #expect(harness.showsContexts)
            #expect(harness.outcome.isItemOpen, "until the finger lets go")
            try await harness.lift()
            #expect(!harness.outcome.isItemOpen)
        }

        @Test func aSwipeRightMidCanvasKeepsTheDrawingOpen() async throws {
            let harness = try GestureHarness(showing: .drawings)
            try await harness.openDrawing()
            try await harness.swipe(from: harness.point(x: 0.3, y: 0.5), to: harness.point(x: 0.9, y: 0.5))
            #expect(harness.outcome.isItemOpen)
        }

        @Test func theLeftEdgeOnAnOpenBookGoesBackToItsGallery() async throws {
            let harness = try GestureHarness(showing: .books)
            try await harness.openBook()
            #expect(harness.outcome.isItemOpen)
            try await dragFromLeftEdge(harness, by: harness.window.bounds.width * 0.7)
            #expect(harness.outcome == .init(context: .books, isFirstScreen: true, isItemOpen: false))
        }
    }
#endif
