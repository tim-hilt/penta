import CoreGraphics
import Testing

@testable import penta

@MainActor @Suite struct ScrubberTests {
    let view = FakeBookView()
    let handle = ReaderHandle()

    init() { handle.view = view }

    @Test func theThumbFollowsTheViewportAndShowsWhileItMoves() async throws {
        let scrubber = Scrubber(handle: handle, linger: .milliseconds(50))
        #expect(!scrubber.isShowing)
        view.scrubFraction = 0.3
        scrubber.viewportMoved()
        #expect(scrubber.fraction == 0.3)
        #expect(scrubber.isShowing)
        #expect(await eventually { !scrubber.isShowing }, "it fades once the viewport is still")
    }

    @Test func draggingScrubsFromWhereTheThumbWasAsOneJump() {
        let scrubber = Scrubber(handle: handle)
        view.scrubFraction = 0.2
        scrubber.viewportMoved()

        scrubber.grab()
        #expect(scrubber.label == .page("3"))
        scrubber.drag(by: 0.1)
        scrubber.drag(by: 0.5)
        view.scrubFraction = 0.69
        scrubber.release()

        #expect(view.calls == ["begin", "0.3", "0.7", "end"])
        #expect(scrubber.label == nil)
        #expect(scrubber.fraction == 0.69, "it settles where the viewport is")
    }

    @Test func theThumbStaysWithinTheTrack() {
        let scrubber = Scrubber(handle: handle)
        scrubber.grab()
        scrubber.drag(by: -1)
        scrubber.drag(by: 2)
        #expect(view.calls == ["begin", "0.0", "1.0"])
    }

    @Test func aPressWithoutADragIsNoScrub() {
        let scrubber = Scrubber(handle: handle)
        scrubber.grab()
        scrubber.release()
        #expect(view.calls.isEmpty)
    }

    @Test func whileDraggedTheViewportMovingNamesThePlaceButLeavesTheThumb() {
        let scrubber = Scrubber(handle: handle)
        scrubber.grab()
        scrubber.drag(by: 0.5)
        view.scrubFraction = 0.1
        view.scrubLabel = .page("9")
        scrubber.viewportMoved()
        #expect(scrubber.fraction == 0.5)
        #expect(scrubber.label == .page("9"))
    }

    @Test func itStaysShownWhileDragged() async throws {
        let scrubber = Scrubber(handle: handle, linger: .milliseconds(20))
        scrubber.grab()
        try await Task.sleep(for: .milliseconds(100))
        #expect(scrubber.isShowing)
        scrubber.release()
        #expect(await eventually { !scrubber.isShowing })
    }

    @Test func tappingTheTrackIsOneJump() {
        let scrubber = Scrubber(handle: handle)
        scrubber.jump(to: 0.75)
        #expect(view.calls == ["begin", "0.75", "end"])
        #expect(scrubber.fraction == 0.75)
    }
}

/// A book view that records the Scrubs asked of it.
@MainActor final class FakeBookView: ReaderBookView {
    var scrubFraction: Double? = 0
    var scrubLabel: PlaceName? = .page("3")
    private(set) var calls: [String] = []

    func beginScrub() { calls.append("begin") }
    func scrub(to fraction: Double) { calls.append("\((fraction * 100).rounded() / 100)") }
    func endScrub() { calls.append("end") }

    var topOfViewport: Place? { nil }
    func jump(to place: Place) {}
    func goBack() {}
    func backDidChange(to place: Place?) {}
    func zoomIn() {}
    func zoomOut() {}
    func zoomToFitWidth() {}
    func highlightSelection() {}
    func presentFind() {}
    #if os(macOS)
        func findNext() {}
        func findPrevious() {}
    #endif
    func popoverPoint(of comment: PageComment) async -> CGPoint? { nil }
}
