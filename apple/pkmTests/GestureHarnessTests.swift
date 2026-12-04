#if os(iOS)
    import Testing
    import UIKit

    @testable import pkm

    /// Today's swipes on an iPhone, played into the app's window as touches: which Context, screen and
    /// row action a gesture leaves.
    @MainActor @Suite struct GestureHarnessTests {
        @Test func aSwipeMidScreenOffTheRowsSwitchesContext() async throws {
            let harness = try GestureHarness(showing: .notes)
            try await harness.swipe(from: harness.point(x: 0.8, y: 0.75), to: harness.point(x: 0.2, y: 0.75))
            #expect(harness.outcome == .init(context: .drawings, isFirstScreen: true, revealedAction: nil))
        }

        @Test func aSwipeMidRowInNotesRevealsDelete() async throws {
            let harness = try GestureHarness(showing: .notes)
            try await harness.swipe(from: harness.point(x: 0.9, y: 0.2), to: harness.point(x: 0.5, y: 0.2))
            #expect(harness.outcome == .init(context: .notes, isFirstScreen: true, revealedAction: "Delete"))
        }

        @Test func aSwipeFromTheLeftEdgeOnAFilterGoesBack() async throws {
            let harness = try GestureHarness(showing: .tasks, opensFilter: true)
            #expect(!harness.outcome.isFirstScreen)
            try await harness.swipe(from: harness.point(x: 0.005, y: 0.5), to: harness.point(x: 0.7, y: 0.5))
            #expect(harness.outcome == .init(context: .tasks, isFirstScreen: true, revealedAction: nil))
        }

        @Test func aTouchAtAScreenEdgeBeginsAnEdgePanAndOneMidScreenDoesNot() async throws {
            // The canary for the synthesized edge flag: edge swipes of later tests rest on it.
            final class Spy: NSObject {
                var began: [UIRectEdge] = []
                @objc func handle(_ pan: UIScreenEdgePanGestureRecognizer) {
                    if pan.state == .began { began.append(pan.edges) }
                }
            }
            let harness = try GestureHarness(showing: .notes)
            let spy = Spy()
            for edges in [UIRectEdge.left, .right] {
                let pan = UIScreenEdgePanGestureRecognizer(target: spy, action: #selector(Spy.handle))
                pan.edges = edges
                harness.tabs.view.addGestureRecognizer(pan)
            }
            let y = harness.point(x: 0, y: 0.75).y
            try await harness.swipe(from: CGPoint(x: 4, y: y), to: harness.point(x: 0.5, y: 0.75))
            try await harness.swipe(from: harness.point(x: 0.5, y: 0.75), to: harness.point(x: 0.4, y: 0.75))
            try await harness.swipe(
                from: CGPoint(x: harness.window.bounds.width - 4, y: y), to: harness.point(x: 0.5, y: 0.75))
            #expect(spy.began == [.left, .right])
        }
    }
#endif
