import XCTest

/// The large layout's toolbar and properties panel take taps: on an iPad the
/// navigation bar once covered them and took the taps itself.
@MainActor final class ToolBarUITests: XCTestCase {
    func testTheToolbarAndPanelTakeTaps() throws {
        try XCTSkipIf(UIDevice.current.userInterfaceIdiom == .phone, "the large layout only")
        continueAfterFailure = false
        let app = XCUIApplication()
        app.launchArguments = ["-UITestingOpenSampleDrawing"]
        app.launch()
        for name in ["Diamond", "Hand", "Keep tool selected"] {
            let button = app.buttons[name]
            XCTAssertTrue(button.waitForExistence(timeout: 10), name)
            button.tap()
            XCTAssertTrue(button.isSelected, "\(name) takes the tap")
        }
        app.buttons["Diamond"].tap()
        let thin = app.buttons["Thin"]
        XCTAssertTrue(thin.waitForExistence(timeout: 5), "the panel shows")
        thin.tap()
        XCTAssertTrue(thin.isSelected, "the panel takes the tap")
    }
}
