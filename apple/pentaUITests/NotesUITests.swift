import XCTest

/// Web Links in the Notes list; the list itself is in `AppViewsTests`.
@MainActor final class NotesUITests: XCTestCase {
    /// A Web Link in a row's Title opens its page in Safari inside the app, not the Note.
    func testAWebLinkInARowsTitleOpensThePageAndNotTheNote() throws {
        continueAfterFailure = false
        let app = XCUIApplication()
        app.launchArguments = ["-UITestingOpenNotes"]
        app.launch()
        let link = app.links["docs"]
        XCTAssertTrue(link.waitForExistence(timeout: 10))

        link.tap()

        XCTAssertTrue(app.otherElements["TopBrowserBar"].waitForExistence(timeout: 10))
        XCTAssertFalse(app.descendants(matching: .any)["note-body"].exists)
    }
}
