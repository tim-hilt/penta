import XCTest

/// Custom Themes in Settings: create from the "+" card, Cancel, Done, Duplicate and Delete.
@MainActor final class ThemesUITests: XCTestCase {
    private var app: XCUIApplication!

    override func setUpWithError() throws {
        continueAfterFailure = false
        app = XCUIApplication()
        app.launchArguments = ["-UITestingOpenSettings"]
        app.launch()
        XCTAssertTrue(app.buttons["theme-add"].waitForExistence(timeout: 10))
    }

    private func card(_ name: String) -> XCUIElement {
        app.buttons.matching(NSPredicate(format: "label == %@", name)).firstMatch
    }

    /// The card, scrolled into view: the cards are a lazy grid in a form.
    private func shown(_ name: String) -> XCUIElement {
        for _ in 0..<4 where !card(name).isHittable { app.swipeUp() }
        return card(name)
    }

    private func options(_ name: String) -> XCUIElement { app.buttons["\(name) options"] }

    private func rename(to name: String) {
        let field = app.textFields["theme-name"]
        XCTAssertTrue(field.waitForExistence(timeout: 5))
        field.tap()
        field.press(forDuration: 1)
        if app.menuItems["Select All"].waitForExistence(timeout: 2) { app.menuItems["Select All"].tap() }
        field.typeText(name)
    }

    func testCreateCancelDoneDuplicateAndDelete() {
        app.buttons["theme-add"].tap()
        rename(to: "Dusk")
        app.buttons["theme-cancel"].tap()
        XCTAssertTrue(app.buttons["theme-add"].waitForExistence(timeout: 5))
        XCTAssertFalse(card("Dusk").exists, "Cancel saves nothing")

        app.buttons["theme-add"].tap()
        rename(to: "Dusk")
        app.buttons["theme-done"].tap()
        XCTAssertTrue(card("Dusk").waitForExistence(timeout: 5), "Done saves and shows the card")

        shown("Dusk").tap()
        options("Dusk").tap()
        app.buttons["theme-duplicate"].tap()
        XCTAssertTrue(app.textFields["theme-name"].waitForExistence(timeout: 5))
        app.buttons["theme-done"].tap()
        XCTAssertTrue(shown("Dusk copy").waitForExistence(timeout: 5))

        options("Dusk copy").tap()
        app.buttons["theme-delete"].tap()
        XCTAssertTrue(card("Dusk copy").waitForNonExistence(timeout: 5))
        XCTAssertTrue(card("Dusk").exists)
    }

    func testProvidedThemesOfferNoDeleteOrEdit() {
        options("Mint").tap()
        XCTAssertTrue(app.buttons["theme-duplicate"].waitForExistence(timeout: 5))
        XCTAssertFalse(app.buttons["theme-delete"].exists)
        XCTAssertFalse(app.buttons["theme-edit"].exists)
    }
}
