#if os(macOS)
    import XCTest

    /// Each Mac Window is a complete app: its own Context, titled by it. Not on iOS: a second scene can't be scripted.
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
    }
#endif
