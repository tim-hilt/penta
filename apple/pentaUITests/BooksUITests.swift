import XCTest

/// The Books Gallery, with the sample Books in a temporary Library.
@MainActor final class BooksUITests: XCTestCase {
    private var app: XCUIApplication!

    override func setUp() {
        continueAfterFailure = false
        app = XCUIApplication()
        app.launchArguments = ["-UITestingOpenBooks"]
        app.launch()
    }

    /// The confirmation is a lone Delete button next to the cell, like Photos'.
    func testDeletingAsksWithALoneDeleteButtonAtTheCell() {
        let cell = app.buttons.matching(NSPredicate(format: "identifier BEGINSWITH 'book-'")).firstMatch
        XCTAssertTrue(cell.waitForExistence(timeout: 10))
        let identifier = cell.identifier

        cell.press(forDuration: 1)
        app.buttons["delete"].tap()

        let confirm = app.buttons["delete-confirm"].firstMatch
        XCTAssertTrue(confirm.waitForExistence(timeout: 5))
        let shot = XCTAttachment(screenshot: app.screenshot())
        shot.name = "delete-confirmation"
        shot.lifetime = .keepAlways
        add(shot)
        XCTAssertTrue(isDialog(confirm, at: cell), "the button is at the cell \(cell.frame), not \(confirm.frame)")
        let texts = app.staticTexts.matching(NSPredicate(format: "label CONTAINS[c] 'delete'"))
        XCTAssertEqual(texts.count, 0, "no title or message")

        confirm.tap()

        XCTAssertTrue(app.buttons[identifier].waitForNonExistence(timeout: 5), "the Book is gone")
    }

    /// A new page Comment opens in editing with the keyboard up, for typing right away.
    func testAddingAPageCommentOpensTheKeyboard() throws {
        app.terminate()
        app.launchArguments = ["-UITestingOpenReader"]
        app.launch()
        let emptySpot = app.windows.firstMatch.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.7))
        let add = app.descendants(matching: .any)["Add Comment"].firstMatch
        for _ in 0..<3 where !add.exists {
            emptySpot.press(forDuration: 1)
            _ = add.waitForExistence(timeout: 3)
        }
        add.tap()

        XCTAssertTrue(app.textViews.firstMatch.waitForExistence(timeout: 5))
        XCTAssertTrue(app.keyboards.firstMatch.waitForExistence(timeout: 5), "the keyboard is up")
    }

    /// Dragging the Scrubber's thumb, faded or not, Scrubs through the Book as one Jump;
    /// clicking its track does nothing.
    func testDraggingTheScrubberScrubsAsOneJump() throws {
        app.terminate()
        app.launchArguments = ["-UITestingOpenReader"]
        app.launch()
        let thumb = app.descendants(matching: .any)["scrubber"].firstMatch
        XCTAssertTrue(thumb.waitForExistence(timeout: 10))
        Thread.sleep(forTimeInterval: 2)  // faded

        let bottom = app.windows.firstMatch.coordinate(withNormalizedOffset: CGVector(dx: 0.97, dy: 0.95))
        thumb.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.5))
            .press(forDuration: 0.1, thenDragTo: bottom)

        // At once: the track only took clicks while the Scrubber showed.
        let released = thumb.frame
        XCTAssertEqual(
            released.maxX, app.windows.firstMatch.frame.maxX, accuracy: 1, "the thumb is on the trailing edge")
        thumb.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.5))
            .withOffset(CGVector(dx: 0, dy: -released.midY / 2))
            .tap()

        let back = app.buttons.matching(NSPredicate(format: "label BEGINSWITH 'Back to'")).firstMatch
        XCTAssertTrue(back.waitForExistence(timeout: 5), "the Scrub is a Jump")
        XCTAssertGreaterThan(released.midY, app.windows.firstMatch.frame.midY, "the thumb stays where it was let go")
        XCTAssertEqual(thumb.frame.minY, released.minY, accuracy: 0.5, "clicking the track doesn't move")
    }

    /// The bars coming and going (Immersive Mode) leave the Scrubber's thumb where it is,
    /// also midway through a short Book, where it moves most per point scrolled.
    func testTogglingTheBarsKeepsTheScrubberStill() throws {
        app.terminate()
        app.launchArguments = ["-UITestingOpenReader"]
        app.launch()
        let thumb = app.descendants(matching: .any)["scrubber"].firstMatch
        XCTAssertTrue(thumb.waitForExistence(timeout: 10))
        let back = app.buttons["back"].firstMatch
        XCTAssertTrue(back.waitForExistence(timeout: 5))
        XCTAssertGreaterThanOrEqual(thumb.frame.minY, back.frame.maxY, "the thumb starts below the bar")
        let window = app.windows.firstMatch
        window.swipeUp()  // also hides the bars
        XCTAssertTrue(back.waitForNonExistence(timeout: 5), "the bars are hidden")
        Thread.sleep(forTimeInterval: 2)  // the scroll settles
        let hidden = thumb.frame

        let middle = window.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.5))
        middle.tap()
        XCTAssertTrue(back.waitForExistence(timeout: 5), "the bars are shown")
        Thread.sleep(forTimeInterval: 1)  // the bars' animation
        XCTAssertEqual(thumb.frame.minY, hidden.minY, accuracy: 0.5, "the thumb stays put as the bars show")

        middle.tap()
        XCTAssertTrue(back.waitForNonExistence(timeout: 5), "the bars are hidden")
        Thread.sleep(forTimeInterval: 1)
        XCTAssertEqual(thumb.frame.minY, hidden.minY, accuracy: 0.5, "the thumb stays put as the bars hide")
    }

    /// Scrolling a PDF and toggling Immersive Mode keeps the app running on an iPad, whose sidebar
    /// (shown before or not) once crashed it while laying out its header.
    func testScrollingAndTogglingImmersiveModeKeepsRunningWithTheSidebar() throws {
        try scrollAndToggleBars(showingSidebar: true)
    }

    func testScrollingAndTogglingImmersiveModeKeepsRunningWithoutTheSidebar() throws {
        try scrollAndToggleBars(showingSidebar: false)
    }

    private func scrollAndToggleBars(showingSidebar: Bool) throws {
        try XCTSkipIf(isPhone, "a phone has no sidebar")
        if showingSidebar {
            showSidebar(app)
            app.cells.staticTexts["Books"].firstMatch.tap()
        }
        let book = app.buttons.matching(NSPredicate(format: "identifier BEGINSWITH 'book-'")).firstMatch
        XCTAssertTrue(book.waitForExistence(timeout: 10))
        book.tap()
        let back = app.buttons["back"].firstMatch
        XCTAssertTrue(back.waitForExistence(timeout: 10))
        let window = app.windows.firstMatch
        window.swipeUp()
        window.swipeUp()
        let middle = window.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.5))
        middle.tap()
        middle.tap()
        window.swipeDown()

        XCTAssertEqual(app.state, .runningForeground, "the app keeps running")
    }

    /// A new Comment on a Highlight opens in editing with the keyboard up.
    func testAddingAHighlightCommentOpensTheKeyboard() throws {
        app.terminate()
        app.launchArguments = ["-UITestingOpenReader"]
        app.launch()
        let word = app.staticTexts["Zettelkasten in Practice"].firstMatch
        XCTAssertTrue(word.waitForExistence(timeout: 10))
        let highlight = app.descendants(matching: .any)["Highlight"].firstMatch
        for _ in 0..<3 where !highlight.exists {
            word.press(forDuration: 1)
            _ = highlight.waitForExistence(timeout: 3)
        }
        highlight.tap()
        Thread.sleep(forTimeInterval: 1)
        word.tap()
        let add = app.buttons["Add Comment"].firstMatch
        XCTAssertTrue(add.waitForExistence(timeout: 5))
        add.tap()

        XCTAssertTrue(app.textViews.firstMatch.waitForExistence(timeout: 5))
        XCTAssertTrue(app.keyboards.firstMatch.waitForExistence(timeout: 5), "the keyboard is up")
    }

    /// On Dark Pages the text stays readable while a selection shows, also after an earlier one and a scroll.
    func testDarkPagesStayReadableWhileSelectingAgain() throws {
        app.terminate()
        app.launchArguments = ["-UITestingOpenReader"]
        app.launch()
        let title = app.staticTexts["Zettelkasten in Practice"].firstMatch
        XCTAssertTrue(title.waitForExistence(timeout: 10))
        app.buttons["Page Style"].firstMatch.tap()
        app.buttons["Dark Pages"].firstMatch.tap()
        let window = app.windows.firstMatch
        window.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.9)).tap()  // closes the popover

        let highlight = app.descendants(matching: .any)["Highlight"].firstMatch
        func select() {
            for _ in 0..<3 where !highlight.exists {
                title.press(forDuration: 1)
                _ = highlight.waitForExistence(timeout: 3)
            }
            XCTAssertTrue(highlight.exists, "the title is selected")
        }
        select()
        highlight.tap()
        XCTAssertTrue(highlight.waitForNonExistence(timeout: 5))
        let start = window.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.6))
        start.press(
            forDuration: 0.05, thenDragTo: start.withOffset(CGVector(dx: 0, dy: -40)), withVelocity: .slow,
            thenHoldForDuration: 0.3)
        select()

        // Text of a page in view, clear of the edit menu: the next page's title on an iPhone, which shows parts
        // of two; the one page an iPad shows has its title, right of the selected word, at the top.
        let text =
            isPhone ? CGRect(x: 0, y: 0.6, width: 1, height: 0.35) : CGRect(x: 0.55, y: 0.28, width: 0.35, height: 0.08)
        XCTAssertTrue(window.showsShades(in: text), "the text shows")
    }
}
