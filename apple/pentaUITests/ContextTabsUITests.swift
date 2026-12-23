import XCTest

/// Each tab keeps its own pushed screens; Settings is a sheet over the screen it was opened from.
/// A phone pushes a Note over the list, so these run on a phone.
@MainActor final class ContextTabsUITests: XCTestCase {
    private var app: XCUIApplication!
    private var noteBody: XCUIElement { app.descendants(matching: .any)["note-body"] }

    override func setUpWithError() throws {
        continueAfterFailure = false
        app = XCUIApplication()
        app.launchArguments = ["-UITestingOpenNotes"]
        app.launch()
        XCTAssertTrue(app.staticTexts["Reading list"].waitForExistence(timeout: 10), "the first screen did not appear")
        try XCTSkipUnless(isCompact(app), "a phone pushes the editor")
        app.staticTexts["Reading list"].tap()
        XCTAssertTrue(noteBody.waitForExistence(timeout: 5))
    }

    func testSwitchingTabsAndBackKeepsThePushedNote() {
        app.tabBars.buttons["Tasks"].tap()
        XCTAssertTrue(app.buttons["add-filter"].waitForExistence(timeout: 10) || app.buttons["add-task"].exists)
        app.tabBars.buttons["Notes"].tap()
        XCTAssertTrue(noteBody.waitForExistence(timeout: 5), "the Note is still open")
    }

    func testEachTabShowsTheAddButtonOfItsScreenInFront() {
        XCTAssertFalse(app.buttons["add-note"].exists, "a pushed Note has no \"+\"")
        app.tabBars.buttons["Drawings"].tap()
        XCTAssertTrue(app.buttons["new-drawing"].waitForExistence(timeout: 5))
        XCTAssertFalse(app.buttons["add-note"].exists, "not the \"+\" of another tab")
        app.tabBars.buttons["Notes"].tap()
        app.tabBars.buttons["Notes"].tap()
        XCTAssertTrue(app.buttons["add-note"].waitForExistence(timeout: 5), "the list's \"+\"")
        XCTAssertFalse(app.buttons["new-drawing"].exists)
    }

    func testTappingTheSelectedTabAgainReturnsToTheFirstScreen() {
        app.tabBars.buttons["Notes"].tap()
        XCTAssertTrue(noteBody.waitForNonExistence(timeout: 5), "the Note is popped")
        XCTAssertTrue(app.buttons["add-note"].waitForExistence(timeout: 5))
    }

    func testAPushedScreenHasNoGearAndSettingsClosesBackToTheList() {
        XCTAssertFalse(app.navigationBars.buttons["settings"].isHittable, "a pushed screen has no gear")
        app.navigationBars.buttons["BackButton"].tap()
        XCTAssertFalse(app.navigationBars.buttons["settings"].exists, "only the Filters list has the gear")
        app.tabBars.buttons["Tasks"].tap()
        app.navigationBars.buttons["settings"].tap()
        app.buttons["close-settings"].tap()
        XCTAssertTrue(app.buttons["add-filter"].waitForExistence(timeout: 5), "back on the Filters list")
    }
}

/// On a phone, swiping left or right on a Context's first screen switches to the neighbouring tab;
/// on a list's rows only off them, as a swipe on a row is the row's.
@MainActor final class ContextSwipeUITests: XCTestCase {
    private var app: XCUIApplication!

    private func launch(_ arguments: String..., waitingFor element: (XCUIApplication) -> XCUIElement) throws {
        continueAfterFailure = false
        app = XCUIApplication()
        app.launchArguments = arguments
        app.launch()
        XCTAssertTrue(element(app).waitForExistence(timeout: 10))
        try XCTSkipUnless(isCompact(app), "the swipe is a phone's")
    }

    /// Drags across `element` from `start` to `end`, fractions of its width, at its height `y`. Slowly, as all
    /// swipes here: a fast drag is over in about 0.2 s, and an app that stalls that long under load misses it.
    private func swipe(on element: XCUIElement, y: Double = 0.5, from start: Double, to end: Double) {
        let point = { (x: Double) in element.coordinate(withNormalizedOffset: CGVector(dx: x, dy: y)) }
        point(start).press(forDuration: 0.05, thenDragTo: point(end), withVelocity: .slow, thenHoldForDuration: 0)
    }

    func testSwipingOffTheRowsSwitchesBothWays() throws {
        try launch("-UITestingOpenNotes") { $0.staticTexts["Reading list"] }
        let window = app.windows.firstMatch
        swipe(on: window, y: 0.75, from: 0.8, to: 0.2)
        XCTAssertTrue(app.buttons["new-drawing"].waitForExistence(timeout: 5), "on to Drawings")
        swipe(on: window, y: 0.75, from: 0.2, to: 0.8)
        XCTAssertTrue(app.buttons["add-note"].waitForExistence(timeout: 5), "back to Notes")
        swipe(on: window, y: 0.75, from: 0.2, to: 0.8)
        XCTAssertTrue(app.buttons["add-filter"].waitForExistence(timeout: 5), "back to Tasks")
    }

    /// Opens Notes with enough of them to scroll and scrolls down: the titles of the top row before
    /// and of a row in sight after.
    private func scrollNotes() throws -> (top: String, seen: String) {
        try launch("-UITestingOpenNotes", "-UITestingManyNotes") { $0.collectionViews["notes-browser"] }
        let rows = app.collectionViews["notes-browser"].cells
        let top = rows.firstMatch.staticTexts.firstMatch.label
        let window = app.windows.firstMatch
        let point = { (y: Double) in window.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: y)) }
        // Above the "+", below the title.
        point(0.7).press(forDuration: 0.05, thenDragTo: point(0.15), withVelocity: .slow, thenHoldForDuration: 1)
        XCTAssertFalse(app.staticTexts[top].isHittable, "the top row scrolled away")
        // Not the first in sight, which may sit under the title.
        return (top, rows.element(boundBy: 2).staticTexts.firstMatch.label)
    }

    /// Taps the tab `name`, after a first tap that brings back the tab bar a scroll down minimised.
    private func tapTab(_ name: String) {
        let minimised = app.tabBars.buttons.matching(NSPredicate(format: "value == 'Collapsed'")).firstMatch
        if minimised.exists { minimised.tap() }
        app.tabBars.buttons[name].tap()
    }

    /// Checks that Notes is in front, scrolled as `scrollNotes` left it.
    private func assertNotesStillScrolled(_ rows: (top: String, seen: String)) {
        XCTAssertTrue(app.buttons["add-note"].waitForExistence(timeout: 5), "the \"+\" of Notes in front")
        XCTAssertTrue(app.staticTexts[rows.seen].isHittable, "the row seen before is still there")
        XCTAssertFalse(app.staticTexts[rows.top].isHittable, "and the top row still scrolled away")
    }

    func testAContextKeepsItsScrollPositionAcrossTabSwitches() throws {
        let rows = try scrollNotes()
        tapTab("Drawings")
        XCTAssertTrue(app.buttons["new-drawing"].waitForExistence(timeout: 5))
        app.tabBars.buttons["Notes"].tap()
        assertNotesStillScrolled(rows)
    }

    func testAScrolledListIsStillScrolledAfterSwipingAwayAndBack() throws {
        let rows = try scrollNotes()
        let window = app.windows.firstMatch
        // On the title, as the rows fill the rest and a swipe on a row is the row's.
        swipe(on: window, y: 0.1, from: 0.8, to: 0.2)
        XCTAssertTrue(app.buttons["new-drawing"].waitForExistence(timeout: 5))
        swipe(on: window, y: 0.75, from: 0.2, to: 0.8)
        assertNotesStillScrolled(rows)
    }

    func testTappingTheSelectedTabOnTheFirstScreenScrollsToTheTop() throws {
        let rows = try scrollNotes()
        tapTab("Notes")
        expectation(for: NSPredicate(format: "isHittable == true"), evaluatedWith: app.staticTexts[rows.top])
        waitForExpectations(timeout: 5)
    }

    func testAShortSlowDragStays() throws {
        try launch("-UITestingOpenNotes") { $0.staticTexts["Reading list"] }
        let window = app.windows.firstMatch
        let point = { (x: Double) in window.coordinate(withNormalizedOffset: CGVector(dx: x, dy: 0.75)) }
        point(0.5).press(forDuration: 0.05, thenDragTo: point(0.4), withVelocity: .slow, thenHoldForDuration: 0)
        XCTAssertTrue(app.buttons["add-note"].waitForExistence(timeout: 5), "still on Notes")
        XCTAssertFalse(app.buttons["new-drawing"].exists)
    }

    func testTwoSwipesInARowGoTwoContextsOn() throws {
        try launch("-UITestingOpenNotes") { $0.staticTexts["Reading list"] }
        let window = app.windows.firstMatch
        swipe(on: window, y: 0.75, from: 0.8, to: 0.2)
        XCTAssertTrue(app.buttons["new-drawing"].waitForExistence(timeout: 5), "on to Drawings")
        swipe(on: window, y: 0.75, from: 0.8, to: 0.2)
        XCTAssertTrue(
            app.descendants(matching: .any)["bookmarks-list"].waitForExistence(timeout: 5), "and on to Bookmarks")
    }

    func testSwipingOnARowShowsItsActions() throws {
        try launch("-UITestingOpenNotes") { $0.staticTexts["Reading list"] }
        swipe(on: app.staticTexts["Reading list"], from: 0.9, to: -0.5)
        XCTAssertTrue(app.buttons["Delete"].waitForExistence(timeout: 5))
        XCTAssertTrue(app.buttons["add-note"].exists, "still on Notes")
    }

    /// Drags from 3 points inside the right (or left) screen edge across `row`, `reach` of the screen wide.
    private func swipeFromEdge(right: Bool, on row: XCUIElement, reach: CGFloat = 2 / 3) {
        let width = app.windows.firstMatch.frame.width
        let origin = app.windows.firstMatch.coordinate(withNormalizedOffset: .zero)
        let point = { (x: CGFloat) in origin.withOffset(CGVector(dx: x, dy: row.frame.midY)) }
        let (start, end) = right ? (width - 3, width * (1 - reach)) : (3, width * reach)
        point(start).press(forDuration: 0.05, thenDragTo: point(end), withVelocity: .slow, thenHoldForDuration: 0)
    }

    func testSwipingFromTheRightEdgeOnARowSwitchesToTheNextContext() throws {
        try launch("-UITestingOpenNotes") { $0.staticTexts["Reading list"] }
        swipeFromEdge(right: true, on: app.staticTexts["Reading list"])
        XCTAssertTrue(app.buttons["new-drawing"].waitForExistence(timeout: 5), "on to Drawings")
    }

    func testSwipingFromTheLeftEdgeOnARowSwitchesToThePreviousContext() throws {
        try launch("-UITestingOpenNotes") { $0.staticTexts["Reading list"] }
        swipeFromEdge(right: false, on: app.staticTexts["Reading list"])
        XCTAssertTrue(app.buttons["add-filter"].waitForExistence(timeout: 5), "back to Tasks")
    }

    func testSwipingFromTheLeftEdgeOnABookmarkSwitchesToDrawings() throws {
        try launch("-UITestingOpenBookmarks") { $0.descendants(matching: .any)["bookmarks-list"].cells.firstMatch }
        swipeFromEdge(right: false, on: app.descendants(matching: .any)["bookmarks-list"].cells.firstMatch)
        XCTAssertTrue(app.buttons["new-drawing"].waitForExistence(timeout: 5), "back to Drawings")
    }

    func testSwipingFromTheRightEdgeOnAnOpenArticleStays() throws {
        try launch("-UITestingOpenArticle") { $0.buttons["article-find"] }
        swipeFromEdge(right: true, on: app.windows.firstMatch)
        XCTAssertTrue(app.buttons["article-find"].waitForExistence(timeout: 5))
        XCTAssertTrue(app.buttons["article-find"].isHittable, "still reading")
    }

    func testSwipingFromTheRightEdgeOnAFiltersRowSwitchesToNotesAndBackToTheFilter() throws {
        try launch("-UITestingOpenTasks", "-UITestingOpenNotes") { $0.staticTexts["Book the dentist"] }
        swipeFromEdge(right: true, on: app.staticTexts["Book the dentist"])
        XCTAssertTrue(app.buttons["add-note"].waitForExistence(timeout: 5), "on to Notes")
        XCTAssertFalse(app.buttons["Reject"].exists)
        swipeFromEdge(right: false, on: app.staticTexts["Reading list"])
        XCTAssertTrue(app.staticTexts["Book the dentist"].waitForExistence(timeout: 5), "back to the Filter")
    }

    func testSwipingFromTheRightEdgeOnAHalfOpenTaskSwitchesToNotes() throws {
        try launch("-UITestingOpenTasks") { $0.staticTexts["Book the dentist"] }
        let row = app.staticTexts["Book the dentist"]
        let origin = app.windows.firstMatch.coordinate(withNormalizedOffset: .zero)
        let width = app.windows.firstMatch.frame.width
        let point = { (x: CGFloat) in origin.withOffset(CGVector(dx: width * x, dy: row.frame.midY)) }
        point(0.9).press(forDuration: 0.05, thenDragTo: point(0.7), withVelocity: .slow, thenHoldForDuration: 0)
        XCTAssertTrue(app.buttons["Reject"].waitForExistence(timeout: 3), "half open")
        swipeFromEdge(right: true, on: row)
        XCTAssertTrue(app.buttons["add-note"].waitForExistence(timeout: 5), "on to Notes")
    }

    func testSwipingFromTheLeftEdgeOnAFilterGoesBackToTheFiltersList() throws {
        try launch("-UITestingOpenTasks") { $0.staticTexts["Book the dentist"] }
        // The system's back swipe cancels about every third drag that stops at two thirds of the screen,
        // as the synthesized drag slows down at its end.
        swipeFromEdge(right: false, on: app.staticTexts["Book the dentist"], reach: 0.95)
        XCTAssertTrue(app.buttons["add-filter"].waitForExistence(timeout: 5), "back on the Filters list")
    }

    func testSwipingOnABookSwitches() throws {
        try launch("-UITestingOpenBooks") {
            $0.buttons.matching(NSPredicate(format: "identifier BEGINSWITH 'book-'")).firstMatch
        }
        let book = app.buttons.matching(NSPredicate(format: "identifier BEGINSWITH 'book-'")).firstMatch
        let window = app.windows.firstMatch
        let start = window.coordinate(withNormalizedOffset: .zero)
            .withOffset(CGVector(dx: book.frame.midX, dy: book.frame.midY))
        start.press(
            forDuration: 0.05, thenDragTo: start.withOffset(CGVector(dx: 250, dy: 0)), withVelocity: .slow,
            thenHoldForDuration: 0)
        XCTAssertTrue(
            app.descendants(matching: .any)["bookmarks-list"].waitForExistence(timeout: 5), "back to Bookmarks")
    }
}
