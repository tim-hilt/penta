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

    /// ⌘K (or the `key` given), again if the first one came before the window took keys.
    private func openMenu(_ app: XCUIApplication, key: String = "k") -> XCUIElement {
        let field = app.descendants(matching: .any)["command-menu-field"].firstMatch
        for _ in 0..<3 {
            app.typeKey(key, modifierFlags: .command)
            if field.waitForExistence(timeout: 3) { break }
        }
        return field
    }

    /// Types on the keyboard's keys: the field takes the focus as the menu opens, but its accessibility
    /// representation hides that from `typeText`. The first letter is capital.
    private func type(_ text: String, in app: XCUIApplication) {
        XCTAssertTrue(app.keys[String(text.prefix(1)).uppercased()].waitForExistence(timeout: 5))
        for (index, letter) in text.enumerated() {
            let key = letter == " " ? "space" : index == 0 ? String(letter).uppercased() : String(letter)
            // The keys change from capitals to small letters after the first. Not `isHittable`: XCUITest
            // takes the modal panel for an alert, and no key is ever hittable under it.
            let button = app.keys[key]
            _ = button.waitForExistence(timeout: 3)
            button.tap()
        }
    }

    func testCommandKTypeReturnOpensANote() throws {
        continueAfterFailure = false
        let app = try launchNotes()

        let field = openMenu(app)
        XCTAssertTrue(field.exists)
        type("reading", in: app)
        // The Return key is "Return" on an iPhone and "Go" on an iPad.
        app.keyboards.buttons.matching(NSPredicate(format: "identifier IN {'Return', 'Go'}")).firstMatch.tap()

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

    /// Nothing matches "buy milk", so the first row is "New Task 'Buy milk'", which Return runs, as ⌘Return
    /// does for any selection. XCUITest's ⌘Return does not reach the simulator's field (see ticket 08).
    func testATypedTaskIsAddedWithoutSwitchingContext() throws {
        continueAfterFailure = false
        let app = try launchNotes()

        let field = openMenu(app)
        XCTAssertTrue(field.exists)
        type("buy milk", in: app)
        // The Return key is "Return" on an iPhone and "Go" on an iPad.
        app.keyboards.buttons.matching(NSPredicate(format: "identifier IN {'Return', 'Go'}")).firstMatch.tap()

        XCTAssertTrue(app.staticTexts["Task added"].waitForExistence(timeout: 5))
        XCTAssertFalse(field.exists, "adding a Task closes the menu")
        XCTAssertTrue(app.staticTexts["Reading list"].exists, "the Context stays")
    }

    /// ⌘F in a list opens the Command Menu, which replaced its Search; typing a word of a Body finds the
    /// Note, and Return opens it.
    func testCommandFInTheNotesListOpensTheMenuThatFindsANoteByItsBody() throws {
        continueAfterFailure = false
        let app = try launchNotes()

        let field = openMenu(app, key: "f")
        XCTAssertTrue(field.exists)
        type("oat", in: app)
        app.keyboards.buttons.matching(NSPredicate(format: "identifier IN {'Return', 'Go'}")).firstMatch.tap()

        XCTAssertTrue(app.descendants(matching: .any)["note-body"].waitForExistence(timeout: 5))
        XCTAssertFalse(field.exists)
    }

    func testTheSidebarFieldOpensTheMenu() throws {
        continueAfterFailure = false
        let app = try launchNotes()
        let sidebarField = app.descendants(matching: .any)["command-menu-open"].firstMatch
        try XCTSkipUnless(sidebarField.waitForExistence(timeout: 3), "no sidebar on an iPhone")

        sidebarField.tap()

        XCTAssertTrue(app.descendants(matching: .any)["command-menu-field"].firstMatch.waitForExistence(timeout: 5))
    }

    /// On an iPhone the pull down opens the menu at the top of the list; scrolled down it only scrolls back.
    func testPullDownOpensTheMenuOnlyAtTheTopOfTheList() throws {
        continueAfterFailure = false
        let app = try launchNotes()
        try XCTSkipUnless(
            app.windows.firstMatch.frame.width < 500, "the pull is for touch screens; checked on an iPhone")
        let list = app.descendants(matching: .any)["notes-browser"].firstMatch
        let field = app.descendants(matching: .any)["command-menu-field"].firstMatch

        // Scrolled down, then pulled back part of the way: the list is not at the top, so it only scrolls.
        let top = list.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.3))
        let middle = list.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.45))
        let bottom = list.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.8))
        bottom.press(forDuration: 0.05, thenDragTo: top, withVelocity: .slow, thenHoldForDuration: 1)
        top.press(forDuration: 0.05, thenDragTo: middle, withVelocity: .slow, thenHoldForDuration: 1)
        XCTAssertFalse(field.exists, "a list not at the top only scrolls")

        // Pulled on to the top and beyond: it opens.
        top.press(forDuration: 0.05, thenDragTo: bottom, withVelocity: .slow, thenHoldForDuration: 0)
        XCTAssertTrue(field.waitForExistence(timeout: 5), "the pull at the top opens the menu")
    }
}
