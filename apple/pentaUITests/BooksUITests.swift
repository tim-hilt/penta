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
        XCTAssertTrue(
            (cell.frame.minX...cell.frame.maxX).contains(confirm.frame.midX), "the button is at the cell")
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

    func testAddingAHighlightCommentOpensTheKeyboard() throws {
        app.terminate()
        app.launchArguments = ["-UITestingOpenReader"]
        app.launch()
        let word = app.windows.firstMatch.coordinate(withNormalizedOffset: CGVector(dx: 0.25, dy: 0.415))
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
}
