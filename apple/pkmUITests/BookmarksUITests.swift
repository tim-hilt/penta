import XCTest

/// The Reader of a Bookmark's Article, with the sample Article in a temporary store.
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

    func testTheMagnifierOpensTheFindBar() {
        launch("-UITestingOpenArticle")
        let magnifier = app.buttons["article-find"]
        XCTAssertTrue(magnifier.waitForExistence(timeout: 10))
        XCTAssertFalse(count.exists)
        magnifier.tap()
        XCTAssertTrue(app.searchFields.firstMatch.waitForExistence(timeout: 5))
    }
}
