import XCTest

/// The Command Menu: ⌘K opens it from anywhere, typing finds Items, Return opens the first.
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

    /// ⌘K (or the `key` given), again if the first one came before the window took keys.
    private func openMenu(_ app: XCUIApplication, key: String = "k") -> XCUIElement {
        let field = app.descendants(matching: .any)["command-menu-field"].firstMatch
        for _ in 0..<3 {
            app.typeKey(key, modifierFlags: .command)
            if field.waitForExistence(timeout: 3) { break }
        }
        return field
    }

    /// Types with key events, once the field has the focus: its accessibility representation hides that from
    /// `typeText`, and before each tap on a key XCUITest spends seconds on the modal menu, which it takes for an alert.
    private func type(_ text: String, in app: XCUIApplication) {
        // A hardware key event (⌘K) can keep an iPad's software keyboard away; the focus follows the menu either way.
        _ = app.keyboards.firstMatch.waitForExistence(timeout: 3)
        for letter in text { app.typeKey(String(letter), modifierFlags: []) }
    }

    /// Taps the keyboard's Return, which XCUITest's Return key event does not reach the field for, unless the
    /// keyboard is away (see `type`).
    private func tapReturn(in app: XCUIApplication) {
        // The Return key is "Return" on an iPhone and "Go" on an iPad.
        let key = app.keyboards.buttons.matching(NSPredicate(format: "identifier IN {'Return', 'Go'}")).firstMatch
        if key.exists {
            key.tap()
        } else {  // no Return to tap: the first row, which is the one Return runs
            app.descendants(matching: .any)["command-menu-results"].firstMatch.buttons.firstMatch.tap()
        }
    }

    func testCommandKTypeReturnOpensANote() throws {
        continueAfterFailure = false
        let app = try launchNotes()

        let field = openMenu(app)
        XCTAssertTrue(field.exists)
        type("reading", in: app)
        tapReturn(in: app)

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
        let close = app.buttons["command-menu-close"]
        if close.exists {
            close.tap()
            XCTAssertFalse(field.exists, "Close closes the full-screen layer, which has no outside")
        } else {
            app.windows.firstMatch.coordinate(withNormalizedOffset: CGVector(dx: 0.01, dy: 0.5)).tap()
            XCTAssertFalse(field.exists, "a click outside closes it")
        }
    }

    /// Nothing matches "buy milk", so the first row is "New Task 'Buy milk'", which Return runs, as ⌘Return
    /// does for any selection. XCUITest's ⌘Return does not reach the simulator's field (see ticket 08).
    /// The Task is looked up in the menu rather than its "Task added": that shows for 2 s, which a loaded
    /// simulator spends on the tap alone (`CommandRunnerTests` covers it).
    func testATypedTaskIsAddedWithoutSwitchingContext() throws {
        continueAfterFailure = false
        let app = try launchNotes()

        let field = openMenu(app)
        XCTAssertTrue(field.exists)
        type("Buy milk", in: app)
        tapReturn(in: app)

        XCTAssertTrue(field.waitForNonExistence(timeout: 5), "adding a Task closes the menu")
        XCTAssertTrue(app.staticTexts["Reading list"].exists, "the Context stays")
        XCTAssertTrue(openMenu(app).exists)
        type("milk", in: app)
        XCTAssertTrue(app.descendants(matching: .any)["Task, Buy milk"].firstMatch.waitForExistence(timeout: 5))
    }

    /// ⌘F in a list opens the Command Menu, which replaced its Search; typing a word of a Body finds the
    /// Note, and Return opens it.
    func testCommandFInTheNotesListOpensTheMenuThatFindsANoteByItsBody() throws {
        continueAfterFailure = false
        let app = try launchNotes()

        let field = openMenu(app, key: "f")
        XCTAssertTrue(field.exists)
        type("oat", in: app)
        tapReturn(in: app)

        XCTAssertTrue(app.descendants(matching: .any)["note-body"].waitForExistence(timeout: 5))
        XCTAssertFalse(field.exists)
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

    /// On an iPhone the pull down opens the menu at the top of the list; a drag that began down the list
    /// only scrolls, even on past the top.
    func testPullDownOpensTheMenuOnlyAtTheTopOfTheList() throws {
        continueAfterFailure = false
        let app = try launchNotes("-UITestingManyNotes")
        try XCTSkipUnless(
            app.windows.firstMatch.frame.width < 500, "the pull is for touch screens; checked on an iPhone")
        let list = app.descendants(matching: .any)["notes-browser"].firstMatch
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
