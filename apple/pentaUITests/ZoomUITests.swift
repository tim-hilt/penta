import XCTest

/// The phone's zoom menu, beside the main menu; the large layout's group is in `DrawingViewsTests`.
@MainActor final class ZoomUITests: XCTestCase {
    private var app: XCUIApplication!

    override func setUpWithError() throws {
        continueAfterFailure = false
        app = XCUIApplication()
        app.launchArguments = ["-UITestingOpenSampleDrawing"]
        app.launch()
        XCTAssertTrue(app.buttons["Hand"].waitForExistence(timeout: 10), "the first screen did not appear")
    }

    private func shows(_ element: XCUIElement, _ value: String) {
        let shown = NSPredicate(format: "value == %@", value)
        wait(for: [expectation(for: shown, evaluatedWith: element)], timeout: 5)
    }

    func testThePhoneMenuResetsAndZoomsToContent() throws {
        try XCTSkipUnless(isPhone, "the phone layout only")
        let menu = app.buttons["zoom-menu"]
        menu.tap()
        app.buttons["Reset"].tap()
        shows(menu, "100%")
        menu.tap()
        XCTAssertTrue(app.buttons["Zoom to Content"].exists)
    }
}
