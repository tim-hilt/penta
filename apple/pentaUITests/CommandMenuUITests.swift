import XCTest

/// Opening and closing the Command Menu; what it finds and runs is in `AppViewsTests`.
@MainActor final class CommandMenuUITests: XCTestCase {
    private func launchNotes(_ arguments: String...) throws -> XCUIApplication {
        let app = XCUIApplication()
        app.launchArguments = ["-UITestingOpenNotes"] + arguments
        app.launch()
        XCTAssertTrue(
            app.descendants(matching: .any)["notes-browser"].firstMatch.waitForExistence(timeout: 10),
            "the first screen did not appear")
        return app
    }

    /// ⌘K, again if the first one came before the window took keys.
    private func openMenu(_ app: XCUIApplication) -> XCUIElement {
        let field = app.descendants(matching: .any)["command-menu-field"].firstMatch
        for _ in 0..<3 {
            app.typeKey("k", modifierFlags: .command)
            if field.waitForExistence(timeout: 3) { break }
        }
        return field
    }

    func testCommandKAgainAndAClickOutsideCloseTheMenu() throws {
        continueAfterFailure = false
        let app = try launchNotes()

        let field = openMenu(app)
        XCTAssertTrue(field.exists)
        app.typeKey("k", modifierFlags: .command)
        XCTAssertFalse(field.exists, "⌘K again closes it")

        XCTAssertTrue(openMenu(app).exists)
        let close = app.buttons["command-menu-close"]
        if close.exists {
            close.tap()
            XCTAssertFalse(field.exists, "Close closes the full-screen layer, which has no outside")
        } else {
            app.windows.firstMatch.coordinate(withNormalizedOffset: CGVector(dx: 0.01, dy: 0.5)).tap()
            XCTAssertFalse(field.exists, "a click outside closes it")
        }
    }

    func testTheSidebarFieldOpensTheMenu() throws {
        continueAfterFailure = false
        try XCTSkipIf(isPhone, "a phone has no sidebar")
        let app = try launchNotes()
        let sidebarField = app.descendants(matching: .any)["command-menu-open"].firstMatch
        if !sidebarField.waitForExistence(timeout: 3) { showSidebar(app) }
        XCTAssertTrue(sidebarField.waitForExistence(timeout: 5))

        sidebarField.tap()

        XCTAssertTrue(app.descendants(matching: .any)["command-menu-field"].firstMatch.waitForExistence(timeout: 5))
    }

    /// The pull down opens the menu at the top of the list; a drag that began down the list only
    /// scrolls, even on past the top.
    func testPullDownOpensTheMenuOnlyAtTheTopOfTheList() throws {
        continueAfterFailure = false
        let app = try launchNotes("-UITestingManyNotes")
        // The list itself: on an iPad, its toolbar's Find button carries the identifier too.
        let list = app.collectionViews["notes-browser"].firstMatch
        let field = app.descendants(matching: .any)["command-menu-field"].firstMatch
        let point = { (y: Double) in list.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: y)) }

        // Scrolled down, then dragged back to the top and on past it: the drag began down the list.
        point(0.8).press(forDuration: 0.05, thenDragTo: point(0.3), withVelocity: .slow, thenHoldForDuration: 1)
        point(0.2).press(forDuration: 0.05, thenDragTo: point(0.95), withVelocity: .slow, thenHoldForDuration: 1)
        XCTAssertFalse(field.waitForExistence(timeout: 2), "a drag that began down the list only scrolls")

        // At the top now, pulled down: it opens.
        point(0.2).press(forDuration: 0.05, thenDragTo: point(0.8), withVelocity: .slow, thenHoldForDuration: 0)
        XCTAssertTrue(field.waitForExistence(timeout: 5), "the pull at the top opens the menu")
    }
}
