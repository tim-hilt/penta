import XCTest

/// Holding a selection handle of a Note's Body at the edge of the screen scrolls the Note and
/// extends the selection with it.
@MainActor final class NoteAutoscrollUITests: XCTestCase {
    private var app: XCUIApplication!
    private var title: XCUIElement { app.textFields["note-title"] }
    private var body: XCUIElement { app.textViews["note-body"] }
    /// The Title's top on screen; `nil` far off screen, where it has no frame or leaves the tree.
    private var titleTop: CGFloat? { title.exists && !title.frame.isNull ? title.frame.minY : nil }

    /// The lowest point the Note shows text at: above the keyboard, which a hardware keyboard keeps
    /// off screen, or else the tab bar.
    private var visibleBottom: CGFloat {
        let edges = [app.keyboards.firstMatch, app.tabBars.firstMatch].filter { $0.exists && !$0.frame.isNull }
        return edges.map(\.frame.minY).reduce(app.windows.firstMatch.frame.maxY, min)
    }

    /// A Note longer than the screen, its Body being edited.
    private func openLongNote() {
        continueAfterFailure = false
        app = XCUIApplication()
        app.launchArguments = ["-UITestingOpenNote"]
        app.launch()
        XCTAssertTrue(body.waitForExistence(timeout: 10))
        // Past the end of the last line: the middle of the Body may hold a link, which a tap opens.
        body.coordinate(withNormalizedOffset: CGVector(dx: 0.95, dy: 0.95)).tap()
        let lines = Int(app.windows.firstMatch.frame.height / 20)
        body.typeText(String(repeating: "word\n", count: lines))
        sleep(1)  // The Body scrolls along with the typing; a tap while it does stops it instead.
    }

    /// Selects a word halfway down to the visible bottom and drags its start or end handle to `y`,
    /// holding it there. The Body's text starts at its left edge.
    private func select(thenDrag handle: SelectionHandle, to y: CGFloat) {
        let origin = app.windows.firstMatch.coordinate(withNormalizedOffset: .zero)
        let left = body.frame.minX
        let line = visibleBottom / 2
        origin.withOffset(CGVector(dx: left + 8, dy: line)).doubleTap()
        sleep(1)
        // UIKit draws the start handle's knob above the word, the end handle's below.
        let grab = handle == .start ? CGVector(dx: left, dy: line - 8) : CGVector(dx: left + 30, dy: line + 14)
        origin.withOffset(grab).press(
            forDuration: 0.3, thenDragTo: origin.withOffset(CGVector(dx: grab.dx, dy: y)), withVelocity: .slow,
            thenHoldForDuration: 3)
    }

    private enum SelectionHandle { case start, end }

    func testHoldingTheStartHandleAtTheTopScrollsUp() {
        openLongNote()
        XCTAssertFalse(title.isHittable, "typing scrolled the Title away")

        select(thenDrag: .start, to: 20)

        _ = title.waitForExistence(timeout: 2)
        // Not `isHittable`: the edit menu may cover the Title.
        XCTAssertGreaterThanOrEqual(titleTop ?? -1, 0, "scrolled up to the Title")
    }

    func testHoldingTheEndHandleAtTheKeyboardScrollsDown() {
        openLongNote()
        for _ in 0..<5 where !title.isHittable { body.swipeDown(velocity: .fast) }
        XCTAssertTrue(title.isHittable)
        let before = title.frame.minY

        select(thenDrag: .end, to: visibleBottom - 5)

        XCTAssertLessThan(titleTop ?? -.infinity, before - 400, "scrolled down well past the screen")
    }
}
