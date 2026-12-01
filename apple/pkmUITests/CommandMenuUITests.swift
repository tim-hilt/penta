import XCTest

/// The Command Menu: ⌘K opens it from anywhere, typing finds Items, Return opens the first.
@MainActor final class CommandMenuUITests: XCTestCase {
    private func launchNotes() throws -> XCUIApplication {
        let app = XCUIApplication()
        app.launchArguments = ["-UITestingOpenNotes"]
        app.launch()
        try XCTSkipUnless(app.staticTexts["Reading list"].waitForExistence(timeout: 10))
        return app
    }

    /// ⌘K, again if the first one came before the window took keys.
    private func openMenu(_ app: XCUIApplication) -> XCUIElement {
        let field = app.textFields["command-menu-field"]
        for _ in 0..<3 {
            app.typeKey("k", modifierFlags: .command)
            if field.waitForExistence(timeout: 3) { break }
        }
        return field
    }

    func testCommandKTypeReturnOpensANote() throws {
        continueAfterFailure = false
        let app = try launchNotes()

        let field = openMenu(app)
        XCTAssertTrue(field.exists)
        XCTAssertEqual(field.value as? String ?? "", "Search or run…", "opens empty")
        field.typeText("reading\n")

        XCTAssertTrue(app.descendants(matching: .any)["note-body"].waitForExistence(timeout: 5))
        XCTAssertFalse(field.exists, "opening an Item closes the menu")
    }

    func testCommandKAgainAndAClickOutsideCloseTheMenu() throws {
        continueAfterFailure = false
        let app = try launchNotes()

        let field = openMenu(app)
        XCTAssertTrue(field.exists)
        app.typeKey("k", modifierFlags: .command)
        XCTAssertFalse(field.exists, "⌘K again closes it")

        XCTAssertTrue(openMenu(app).exists)
        app.windows.firstMatch.coordinate(withNormalizedOffset: CGVector(dx: 0.01, dy: 0.5)).tap()
        XCTAssertFalse(field.exists, "a click outside closes it")
    }
}
