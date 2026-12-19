#if os(macOS)
    import XCTest

    /// Each Mac Window is a complete app: its own Context, titled by it; an Item is open in one only. Not on iOS: a second scene can't be scripted.
    @MainActor final class WindowsUITests: XCTestCase {
        func testANewWindowOpensOnTheFrontContextAndSwitchingItLeavesTheFirstAlone() {
            continueAfterFailure = false
            let app = XCUIApplication()
            app.launchArguments = ["-UITestingOpenNotes"]
            app.launch()
            XCTAssertTrue(app.windows["Notes"].waitForExistence(timeout: 10))

            app.typeKey("n", modifierFlags: .command)
            XCTAssertTrue(
                app.windows.matching(identifier: "Notes").element(boundBy: 1).waitForExistence(timeout: 10),
                "the new Window shows the Context of the one in front")

            app.typeKey("1", modifierFlags: .command)
            XCTAssertTrue(app.windows["Tasks"].waitForExistence(timeout: 5), "the front Window switched")
            XCTAssertEqual(app.windows.matching(identifier: "Notes").count, 1, "the first Window kept its Context")
        }

        func testANoteOpenInAnotherWindowBringsThatWindowForwardAndLeavesThisOneAsItWas() {
            continueAfterFailure = false
            let app = XCUIApplication()
            app.launchArguments = ["-UITestingOpenNotes"]
            app.launch()
            let row = app.staticTexts["Reading list"]
            XCTAssertTrue(row.waitForExistence(timeout: 10))
            row.tap()
            let body = app.descendants(matching: .any)["note-body"]
            XCTAssertTrue(body.waitForExistence(timeout: 5))

            app.typeKey("n", modifierFlags: .command)
            XCTAssertTrue(app.windows.matching(identifier: "Notes").element(boundBy: 1).waitForExistence(timeout: 10))
            XCTAssertEqual(
                app.staticTexts.matching(identifier: "No Note Selected").count, 1, "the new Window has none open")
            app.windows.element(boundBy: 0).staticTexts["Reading list"].firstMatch.tap()

            XCTAssertTrue(
                app.windows.element(boundBy: 0).descendants(matching: .any)["note-body"].waitForExistence(timeout: 5),
                "the Window with the Note came to the front")
            XCTAssertEqual(
                app.descendants(matching: .any).matching(identifier: "note-body").count, 1, "the Note is open once")
            XCTAssertEqual(
                app.staticTexts.matching(identifier: "No Note Selected").count, 1, "the other still shows its list")
        }
    }
#endif
