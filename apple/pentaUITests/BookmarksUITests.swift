import XCTest

/// The Bookmarks list and the Reader of a Bookmark's Article, with sample Bookmarks in a temporary store.
@MainActor final class BookmarksUITests: XCTestCase {
    private var app: XCUIApplication!

    private func launch(_ argument: String) {
        continueAfterFailure = false
        app = XCUIApplication()
        app.launchArguments = [argument]
        app.launch()
    }

    /// The system find bar's "3 of 12" label.
    private var count: XCUIElement {
        app.staticTexts["find.resultLabel"]
    }

    private func next() {
        app.buttons["find.nextButton"].tap()
    }

    func testLaunchingWithFindShowsTheSystemFindBarWithAMatchCountThatNextMoves() {
        launch("-UITestingFindInArticle")
        XCTAssertTrue(count.waitForExistence(timeout: 10), "the system find bar counts the matches")
        let first = count.label
        next()
        let moved = NSPredicate(format: "label != %@", first)
        expectation(for: moved, evaluatedWith: count)
        waitForExpectations(timeout: 5)
    }

    /// The row of the sample Bookmark "Rust in Action".
    private var rust: XCUIElement {
        app.cells.containing(.staticText, identifier: "Rust in Action").firstMatch
    }

    func testSwipingLeftThenDeleteDeletesABookmarkAfterAsking() {
        launch("-UITestingOpenBookmarks")
        XCTAssertTrue(rust.waitForExistence(timeout: 10))
        let delete = app.buttons["Delete"]
        // A synthesized swipe is sometimes lost.
        for _ in 0..<3 where !delete.exists {
            rust.swipeLeft()
            _ = delete.waitForExistence(timeout: 2)
        }
        delete.tap()
        assertAsksAtTheRowThenDeletes()
    }

    func testAFullSwipeDeletesABookmarkAfterAsking() {
        launch("-UITestingOpenBookmarks")
        XCTAssertTrue(rust.waitForExistence(timeout: 10))
        rust.coordinate(withNormalizedOffset: CGVector(dx: 0.9, dy: 0.5))
            .press(forDuration: 0.05, thenDragTo: rust.coordinate(withNormalizedOffset: CGVector(dx: -0.5, dy: 0.5)))
        assertAsksAtTheRowThenDeletes()
    }

    /// The dialog survives the swipe's end, which recycles the row's cell, and points at the row.
    private func assertAsksAtTheRowThenDeletes() {
        let dialog = app.sheets.firstMatch
        XCTAssertTrue(dialog.waitForExistence(timeout: 5), "the dialog asks")
        sleep(1)  // the swipe settles
        XCTAssertTrue(dialog.exists, "the dialog stays")
        let row = rust.frame
        let gap = min(abs(dialog.frame.maxY - row.minY), abs(dialog.frame.minY - row.maxY))
        XCTAssertLessThan(gap, 30, "the dialog points at the row \(row), not \(dialog.frame)")
        dialog.buttons["Delete"].tap()
        expectation(for: NSPredicate(format: "exists == false"), evaluatedWith: rust)
        waitForExpectations(timeout: 5)
    }

    func testTheMagnifierOpensTheFindBar() {
        launch("-UITestingOpenArticle")
        let magnifier = app.buttons["article-find"]
        XCTAssertTrue(magnifier.waitForExistence(timeout: 10))
        XCTAssertFalse(count.exists)
        magnifier.tap()
        XCTAssertTrue(app.searchFields.firstMatch.waitForExistence(timeout: 5))
    }
}
