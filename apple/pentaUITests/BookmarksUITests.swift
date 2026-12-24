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

    /// The bottom row: the dialog must not point at the top one. The samples are Saved in the same
    /// second, so their order differs between launches.
    private var row: XCUIElement!

    private func launchBookmarks() {
        launch("-UITestingOpenBookmarks")
        let bottom = app.cells.element(boundBy: 3)
        XCTAssertTrue(bottom.waitForExistence(timeout: 10))
        row = app.cells.containing(.staticText, identifier: bottom.staticTexts.firstMatch.label).firstMatch
    }

    func testSwipingLeftThenDeleteDeletesABookmarkAfterAsking() {
        launchBookmarks()
        let delete = app.buttons["Delete"]
        // A synthesized swipe is sometimes lost.
        for _ in 0..<3 where !delete.exists {
            row.swipeLeft()
            _ = delete.waitForExistence(timeout: 2)
        }
        delete.tap()
        assertAsksAtTheRowThenDeletes()
    }

    func testAFullSwipeDeletesABookmarkAfterAsking() {
        launchBookmarks()
        row.coordinate(withNormalizedOffset: CGVector(dx: 0.9, dy: 0.5))
            .press(forDuration: 0.05, thenDragTo: row.coordinate(withNormalizedOffset: CGVector(dx: -0.5, dy: 0.5)))
        assertAsksAtTheRowThenDeletes()
    }

    /// The dialog survives the swipe's end, which recycles the row's cell, and points at the row.
    private func assertAsksAtTheRowThenDeletes() {
        let dialog = app.sheets.firstMatch
        XCTAssertTrue(dialog.waitForExistence(timeout: 5), "the dialog asks")
        sleep(1)  // the swipe settles
        XCTAssertTrue(dialog.exists, "the dialog stays")
        XCTAssertTrue(isDialog(dialog, at: row), "the dialog points at the row \(row.frame), not \(dialog.frame)")
        dialog.buttons["Delete"].tap()
        expectation(for: NSPredicate(format: "exists == false"), evaluatedWith: row)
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

    /// A tapped Highlight opens its popover, on iPhone too, with its tip at the tapped line.
    func testTappingAHighlightOpensAPopoverAtIt() throws {
        try XCTSkipUnless(isPhone, "the spot tapped is the iPhone's")
        launch("-UITestingOpenArticle")
        let article = app.textViews.firstMatch
        XCTAssertTrue(article.waitForExistence(timeout: 10))
        // The highlighted heading "What you need".
        let spot = app.windows.firstMatch.coordinate(withNormalizedOffset: CGVector(dx: 0.2, dy: 0.358))
        spot.tap()

        let remove = app.buttons["Remove Highlight"].firstMatch
        XCTAssertTrue(remove.waitForExistence(timeout: 5))
        // Above the line, "Remove Highlight" is the popover's last row, just over its tip.
        let gap = spot.screenPoint.y - remove.frame.maxY
        XCTAssertTrue((0...60).contains(gap), "\(gap) pt between the popover's last row and the tap")
    }
}
