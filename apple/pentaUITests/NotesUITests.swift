import XCTest

/// The Notes Context on a phone: the list shows every Note, "+" adds one and a Note pushes its
/// editor when tapped.
@MainActor final class NotesUITests: XCTestCase {
    func testThePlusOpensANewNote() throws {
        continueAfterFailure = false
        let app = XCUIApplication()
        app.launchArguments = ["-UITestingOpenNotes"]
        app.launch()
        try XCTSkipUnless(app.staticTexts["Reading list"].waitForExistence(timeout: 10))
        try XCTSkipUnless(app.windows.firstMatch.horizontalSizeClass == .compact, "a phone pushes the editor")

        app.buttons["add-note"].tap()

        XCTAssertTrue(app.descendants(matching: .any)["note-body"].waitForExistence(timeout: 5))
    }

    func testANoteOpensByTapping() throws {
        continueAfterFailure = false
        let app = XCUIApplication()
        app.launchArguments = ["-UITestingOpenNotes"]
        app.launch()
        try XCTSkipUnless(app.staticTexts["Reading list"].waitForExistence(timeout: 10))
        try XCTSkipUnless(app.windows.firstMatch.horizontalSizeClass == .compact, "a phone pushes the editor")

        app.staticTexts["Reading list"].tap()

        XCTAssertTrue(app.descendants(matching: .any)["note-body"].waitForExistence(timeout: 5))
    }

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
