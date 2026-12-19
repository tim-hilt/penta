#if os(macOS)
    import XCTest

    /// Each Mac Window is a complete app: its own Context, titled by it; an Item is open in one only. Not on iOS: a
    /// second scene can't be scripted. `make test-ui` runs the iOS Simulator; on a Mac, run `scripts/apple-test.sh`
    /// with `-destination 'platform=macOS' -only-testing:pentaUITests/WindowsUITests` (`SCHEME=pentaUITests`).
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
            XCTAssertTrue(app.windows["Reading list"].waitForExistence(timeout: 5), "titled by its Note")

            app.typeKey("n", modifierFlags: .command)
            let other = app.windows["Notes"]
            XCTAssertTrue(other.waitForExistence(timeout: 10), "the new Window has no Note open")
            other.staticTexts["Reading list"].firstMatch.tap()

            let front = app.windows.element(boundBy: 0)
            wait(
                for: [expectation(for: NSPredicate(format: "title == 'Reading list'"), evaluatedWith: front)],
                timeout: 5)
            XCTAssertEqual(
                app.descendants(matching: .any).matching(identifier: "note-body").count, 1, "the Note is open once")
            XCTAssertTrue(other.exists, "the other still shows its list")
        }
    }
#endif
