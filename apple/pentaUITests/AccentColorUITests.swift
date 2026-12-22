import XCTest

/// The Accent Color in Settings.
@MainActor final class AccentColorUITests: XCTestCase {
    func testResetIsOfferedForAPickedColorOnly() {
        continueAfterFailure = false
        let app = XCUIApplication()
        app.launchArguments = ["-UITestingOpenSettings", "-UITestingAccent=#d6336c"]
        app.launch()
        let reset = app.buttons["accent-color-reset"]
        XCTAssertTrue(reset.waitForExistence(timeout: 10))

        reset.tap()

        XCTAssertTrue(reset.waitForNonExistence(timeout: 5))
    }
}
