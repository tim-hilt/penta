import XCTest

/// What of Tasks is an iPhone's or iPad's: links, swipes, drags, the keyboard and the sheets' bars. The rest is in
/// `TasksViewsTests`.
@MainActor final class TasksUITests: XCTestCase {
    private var app: XCUIApplication!

    override func setUpWithError() throws {
        continueAfterFailure = false
        app = XCUIApplication()
        app.launchArguments = ["-UITestingOpenTasks"]
        app.launch()
        XCTAssertTrue(
            app.staticTexts["Book the dentist"].waitForExistence(timeout: 10), "the first screen did not appear")
    }

    /// The form shown on top of the sheet, which is titled with its Task.
    private func showsForm(of title: String) -> Bool {
        app.navigationBars[title].waitForExistence(timeout: 5)
    }

    /// The row of the Task `title` in the list.
    private func row(_ title: String) -> XCUIElement {
        app.otherElements.matching(identifier: "task-row").containing(.staticText, identifier: title).firstMatch
    }

    /// A Web Link in a row's Title opens its page in Safari inside the app, not the Task.
    func testAWebLinkInARowsTitleOpensThePageAndNotTheTask() {
        let link = app.links["docs"]
        XCTAssertTrue(link.waitForExistence(timeout: 5))
        link.tap()
        XCTAssertTrue(app.otherElements["TopBrowserBar"].waitForExistence(timeout: 10))
        XCTAssertFalse(app.navigationBars["Read the docs first"].exists)
    }

    /// A Web Link in a Description opens its page once, in Safari inside the app, not also in Safari.
    func testAWebLinkInADescriptionOpensThePageOnceInsideTheApp() {
        app.terminate()
        app.launchArguments = ["-UITestingOpenTaskSheet"]
        app.launch()
        let link = app.links["bakery"]
        XCTAssertTrue(link.waitForExistence(timeout: 10))
        link.tap()
        XCTAssertTrue(app.otherElements["TopBrowserBar"].waitForExistence(timeout: 10))
        XCTAssertNotEqual(XCUIApplication(bundleIdentifier: "com.apple.mobilesafari").state, .runningForeground)
    }

    /// A trailing swipe offers Reject; outside a `List` only from iOS 27 on.
    func testARowSwipedLeftOffersReject() throws {
        guard #available(iOS 27, *) else { throw XCTSkip("swipe actions need a List before iOS 27") }
        let reject = app.buttons["Reject"]
        // A synthesized swipe is sometimes lost.
        for _ in 0..<3 where !reject.exists {
            row("Book the dentist").swipeLeft()
            _ = reject.waitForExistence(timeout: 2)
        }
        XCTAssertTrue(reject.exists)
    }

    /// Drag tests are slow and flaky (synthesized presses); they run only with `make test-ui SLOW=1`.
    private func skipUnlessSlow() throws {
        try XCTSkipUnless(ProcessInfo.processInfo.environment["PENTA_SLOW_UI"] == "1", "slow; set SLOW=1")
    }

    /// Drags the row `title` from its middle to `offset` of the row `target`, after a press shorter
    /// than the context menu's, until `landed`. A synthesized press sometimes lifts the row late, so
    /// it holds long at the target, or scrolls instead (with `List` too), so it is tried up to three times.
    private func drag(_ title: String, to target: String, at offset: CGVector, until landed: () -> Bool) {
        for _ in 0..<3 {
            let to = row(target).coordinate(withNormalizedOffset: offset)
            row(title).coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.5))
                .press(forDuration: 0.5, thenDragTo: to, withVelocity: .slow, thenHoldForDuration: 2)
            if landed() { return }
        }
    }

    /// The middle of a row onto the middle of another makes it a Subtask there.
    func testATaskDroppedOntoAnotherBecomesItsSubtask() throws {
        try skipUnlessSlow()
        let parentMarker = row("Reply to Anna's email").staticTexts["Book the dentist"]
        drag("Reply to Anna's email", to: "Book the dentist", at: CGVector(dx: 0.5, dy: 0.5)) {
            parentMarker.waitForExistence(timeout: 2)
        }
        XCTAssertTrue(parentMarker.exists)
    }

    /// Onto the line between two rows, a Task only moves there.
    func testATaskDraggedBetweenRowsOnlyMoves() throws {
        try skipUnlessSlow()
        func isAbove() -> Bool { row("Reply to Anna's email").frame.minY < row("Book the dentist").frame.minY }
        drag("Reply to Anna's email", to: "Book the dentist", at: CGVector(dx: 0.5, dy: 0)) {
            _ = row("Reply to Anna's email").waitForExistence(timeout: 2)
            return isAbove()
        }
        XCTAssertTrue(isAbove())
        XCTAssertFalse(row("Reply to Anna's email").staticTexts["Book the dentist"].exists)
    }

    /// In the sidebar, a Filter is a row of it, and picking it shows its Tasks.
    func testPickingAFilterInTheSidebarShowsItsTasks() throws {
        try XCTSkipIf(isCompact(app), "a phone has no sidebar")
        showSidebar(app)
        let backlog = app.staticTexts["Backlog"]
        XCTAssertTrue(backlog.waitForExistence(timeout: 5))
        backlog.tap()
        XCTAssertTrue(app.staticTexts["Learn Rust"].waitForExistence(timeout: 5))
        XCTAssertFalse(app.staticTexts["Book the dentist"].exists)
    }

    /// The sidebar starts folded, which gives the stack of a phone: the Filter shown leads back to the
    /// Filters list.
    func testAFilterLeadsBackToTheFiltersListWithTheSidebarFolded() throws {
        try XCTSkipIf(isCompact(app), "a phone has no sidebar")
        let back = app.navigationBars["All Tasks"].buttons["Filters"]
        XCTAssertTrue(back.waitForExistence(timeout: 5))
        back.tap()
        XCTAssertTrue(app.staticTexts["@backlog"].waitForExistence(timeout: 5))
    }

    func testASubtasksParentOpensOnTopOrGoesBackWhenJustBelow() {
        let parent = app.buttons["task-parent"]
        func openParent() {
            for _ in 0..<4 where !parent.isHittable { app.collectionViews.firstMatch.swipeUp() }
            parent.tap()
        }
        // Opened from the list: the Parent goes on top, Back returns.
        app.staticTexts["Find the oat milk"].tap()
        XCTAssertTrue(showsForm(of: "Find the oat milk"))
        openParent()
        XCTAssertTrue(showsForm(of: "Buy milk"))
        app.navigationBars.buttons["Find the oat milk"].tap()
        XCTAssertTrue(showsForm(of: "Find the oat milk"))

        // Opened from its Parent: the Parent link goes back to it.
        app.buttons["close-task"].tap()
        XCTAssertTrue(app.navigationBars["Find the oat milk"].waitForNonExistence(timeout: 5))
        app.staticTexts["Buy milk"].firstMatch.tap()  // the row, before its Subtask's Parent marker
        XCTAssertTrue(showsForm(of: "Buy milk"))
        let subtask = app.collectionViews.staticTexts["Find the oat milk"].firstMatch
        for _ in 0..<4 where !subtask.isHittable { app.collectionViews.firstMatch.swipeUp() }
        subtask.tap()
        XCTAssertTrue(showsForm(of: "Find the oat milk"))
        openParent()
        XCTAssertTrue(showsForm(of: "Buy milk"))
        XCTAssertFalse(app.navigationBars["Buy milk"].buttons["Find the oat milk"].exists)
    }

    /// On iPadOS 26 the focused Title once updated the menu bar without end, and the app hung.
    func testATaskIsAddedFromTheNewTaskSheet() {
        app.buttons["add-task"].tap()
        XCTAssertTrue(app.navigationBars["New Task"].waitForExistence(timeout: 5))
        // The field takes the focus as it appears, but its accessibility representation hides
        // that from `typeText`, so the keyboard is tapped.
        XCTAssertTrue(app.keys["C"].waitForExistence(timeout: 5))
        for key in ["C", "a", "l", "l"] { app.keys[key].tap() }
        app.navigationBars["New Task"].buttons["Add"].tap()
        app.navigationBars["New Task"].buttons["Cancel"].tap()
        XCTAssertTrue(app.staticTexts["Call"].waitForExistence(timeout: 5))
    }

    func testAttachOpensThePhotosPicker() {
        app.buttons["add-task"].tap()
        XCTAssertTrue(app.navigationBars["New Task"].waitForExistence(timeout: 5))
        let attach = app.buttons["Attach"]
        XCTAssertTrue(attach.waitForExistence(timeout: 5))
        attach.tap()
        // The picker is the system's, out of process, and opens over the sheet: it brings a navigation bar of its own.
        let picker = app.navigationBars.matching(NSPredicate(format: "identifier BEGINSWITH 'PUPicker'")).firstMatch
        XCTAssertTrue(picker.waitForExistence(timeout: 10), "the picker shows")
    }

    /// The sheet hides the "+" of the Filters list under the Filter too, which stays below when it closes.
    func testTheNewTaskPlusComesBackAfterItsSheet() {
        app.buttons["add-task"].tap()
        XCTAssertTrue(app.navigationBars["New Task"].waitForExistence(timeout: 5))
        app.navigationBars["New Task"].buttons["Cancel"].tap()
        XCTAssertTrue(app.buttons["add-task"].waitForExistence(timeout: 5), "not the Filters list's")
    }

    func testATaskGetsTheTagsPickedAboveTheKeyboardAndItsShortcutTags() {
        app.buttons["add-task"].tap()
        XCTAssertTrue(app.keys["C"].waitForExistence(timeout: 5))
        for key in ["C", "a", "l", "l", "space"] { app.keys[key].tap() }
        typeAt(in: app)
        for key in ["h", "o", "m", "e"] { app.keys[key].tap() }
        let tags = app.buttons["task-tags"]
        XCTAssertTrue(tags.waitForExistence(timeout: 5))
        tags.tap()
        let picker = app.navigationBars["Tags"]
        XCTAssertTrue(picker.waitForExistence(timeout: 5))
        app.buttons["health"].firstMatch.tap()
        picker.buttons["Done"].tap()
        XCTAssertTrue(picker.waitForNonExistence(timeout: 5))
        app.navigationBars["New Task"].buttons["Add"].tap()
        app.navigationBars["New Task"].buttons["Cancel"].tap()
        let call = app.staticTexts["Call"]
        XCTAssertTrue(call.waitForExistence(timeout: 5))
        call.tap()
        XCTAssertTrue(showsForm(of: "Call"))
        let added = app.buttons["task-tags"].label
        XCTAssertTrue(added.contains("health") && added.contains("home"), added)
    }

    func testAChipAboveTheKeyboardCompletesTheAtWord() {
        app.buttons["add-task"].tap()
        XCTAssertTrue(app.keys["C"].waitForExistence(timeout: 5))
        for key in ["C", "a", "l", "l", "space"] { app.keys[key].tap() }
        typeAt(in: app)
        app.keys["h"].tap()
        let chip = app.buttons.matching(identifier: "tag-choice").firstMatch
        XCTAssertTrue(chip.waitForExistence(timeout: 5))
        XCTAssertGreaterThan(chip.frame.minY, app.navigationBars["New Task"].frame.maxY)
        chip.tap()
        XCTAssertTrue(chip.waitForNonExistence(timeout: 5), "the word is complete")
        XCTAssertTrue(app.buttons["task-tags"].label.contains("h"))
    }

    func testASubtaskFieldShowsTheChipsToo() {
        app.staticTexts["Book the dentist"].tap()
        XCTAssertTrue(showsForm(of: "Book the dentist"))
        let add = app.buttons["add-subtask"]
        for _ in 0..<4 where !add.isHittable { app.collectionViews.firstMatch.swipeUp() }
        add.tap()
        XCTAssertTrue(app.keys["C"].waitForExistence(timeout: 5))
        for key in ["C", "a", "l", "l", "space"] { app.keys[key].tap() }
        typeAt(in: app)
        app.keys["h"].tap()
        XCTAssertTrue(app.buttons.matching(identifier: "tag-choice").firstMatch.waitForExistence(timeout: 5))
    }

    #if os(iOS)  // UIPasteboard
        func testAnImageIsCopiedFromItsMenu() {
            app.staticTexts["Buy milk"].firstMatch.tap()
            XCTAssertTrue(showsForm(of: "Buy milk"))
            let description = app.textViews["Description"]
            XCTAssertTrue(description.waitForExistence(timeout: 5))
            for _ in 0..<4 where description.frame.maxY > app.frame.maxY * 0.8 {
                app.collectionViews.firstMatch.swipeUp()
            }
            UIPasteboard.general.items = []

            // The sample's Image sits just above its last line.
            description.coordinate(withNormalizedOffset: CGVector(dx: 0.2, dy: 1))
                .withOffset(CGVector(dx: 0, dy: -60)).press(forDuration: 1)
            let copy = app.buttons["Copy Image to Clipboard"]
            XCTAssertTrue(copy.waitForExistence(timeout: 5))
            copy.tap()
            XCTAssertTrue(UIPasteboard.general.hasImages)
        }
    #endif

    func testTheCloseButtonClosesTheSheetUnlessTheTitleIsEmpty() throws {
        app.staticTexts["Book the dentist"].tap()
        XCTAssertTrue(showsForm(of: "Book the dentist"))
        let close = app.buttons["close-task"]
        guard close.waitForExistence(timeout: 5) else { throw XCTSkip("Mac has Done instead") }
        // The field's accessibility frame is empty, so the tap lands beside the circle, at the end of its line.
        let circle = app.buttons["task-done"]
        // A tap while the sheet still rises is lost.
        for _ in 0..<4 where !app.keyboards.firstMatch.exists {
            sleep(1)
            circle.coordinate(withNormalizedOffset: CGVector(dx: 1, dy: 0.5)).withOffset(CGVector(dx: 200, dy: 0)).tap()
            _ = app.keyboards.firstMatch.waitForExistence(timeout: 2)
        }
        // As in the New Task test, the keyboard is tapped: `typeText` doesn't see the field's focus.
        // A key tap is sometimes lost, so it deletes until the title is empty, with a few taps to spare.
        for _ in 0..<24 where close.isEnabled { app.keys["delete"].tap() }
        let disabled = XCTNSPredicateExpectation(predicate: NSPredicate(format: "isEnabled == false"), object: close)
        wait(for: [disabled], timeout: 5)
        app.keys["B"].tap()
        let enabled = XCTNSPredicateExpectation(predicate: NSPredicate(format: "isEnabled == true"), object: close)
        wait(for: [enabled], timeout: 5)
        close.tap()
        XCTAssertTrue(close.waitForNonExistence(timeout: 5))
    }

    func testRejectInTheSheetsMenuRejectsTheTaskWithAToastToRevert() throws {
        app.staticTexts["Book the dentist"].tap()
        XCTAssertTrue(showsForm(of: "Book the dentist"))
        let more = app.buttons["task-more"]
        guard more.waitForExistence(timeout: 5) else { throw XCTSkip("Mac has Done instead") }
        more.tap()
        app.buttons["Reject"].tap()
        XCTAssertTrue(app.staticTexts["Task Rejected"].waitForExistence(timeout: 5))
        XCTAssertTrue(app.buttons["Revert"].exists)
    }
}

/// Pulling down at the top of a Filter opens the Command Menu, as on the Filters list.
@MainActor final class FilterPullDownUITests: XCTestCase {
    func testPullDownOpensTheCommandMenu() throws {
        continueAfterFailure = false
        let app = XCUIApplication()
        app.launchArguments = ["-UITestingOpenTasks"]
        app.launch()
        let first = app.staticTexts["Book the dentist"]
        XCTAssertTrue(first.waitForExistence(timeout: 10))
        let window = app.windows.firstMatch
        let point = { (y: Double) in window.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: y)) }
        point(0.3).press(forDuration: 0.05, thenDragTo: point(0.9), withVelocity: .slow, thenHoldForDuration: 0)
        XCTAssertTrue(app.descendants(matching: .any)["command-menu-field"].firstMatch.waitForExistence(timeout: 5))
    }
}

/// The Tags page in Settings: a tap on a Tag offers its actions, a swipe only Delete.
@MainActor final class ManageTagsUITests: XCTestCase {
    private var app: XCUIApplication!

    override func setUpWithError() throws {
        continueAfterFailure = false
        app = XCUIApplication()
        app.launchArguments = ["-UITestingOpenSettings", "-UITestingOpenTasks"]  // the latter: sample Tags
        app.launch()
        let link = app.buttons["manage-tags"]
        XCTAssertTrue(link.waitForExistence(timeout: 10), "the first screen did not appear")
        link.tap()
        XCTAssertTrue(app.navigationBars["Tags"].waitForExistence(timeout: 5))
    }

    /// The first Tag's row; the list's header is the cell before it.
    private var tag: XCUIElement { app.cells.element(boundBy: 1) }

    func testASwipeOffersOnlyDelete() {
        tag.swipeLeft()
        XCTAssertTrue(app.buttons["Delete"].waitForExistence(timeout: 5))
        XCTAssertFalse(app.buttons["Edit"].exists)
        XCTAssertFalse(app.buttons["Reset to 0"].exists)
    }

    func testChangeColorOpensThePicker() {
        tag.tap()
        app.buttons["Change Color…"].tap()
        // The picker's content comes from another process, whose first start on a fresh simulator can take over 5 s.
        // Its title is a navigation bar's on an iPhone and loose text on an iPad, so its Grid, Spectrum and Sliders tabs say.
        XCTAssertTrue(app.segmentedControls.firstMatch.waitForExistence(timeout: 20))
    }
}

/// A Video in a Description plays full screen when tapped.
@MainActor final class VideoUITests: XCTestCase {
    func testTappingAVideoPlaysItFullScreen() {
        let app = XCUIApplication()
        app.launchArguments = ["-UITestingOpenVideoTaskSheet"]
        app.launch()
        let description = app.textViews["Description"]
        XCTAssertTrue(description.waitForExistence(timeout: 10))
        // Drag the sheet's own list, from its margin as the Description scrolls too: a drag or tap outside the
        // sheet closes it, on an iPad where it floats. A drag may also lift the sheet to its full height.
        let sheetList = app.collectionViews.containing(.textView, identifier: "Description").firstMatch
        for _ in 0..<4 where !description.isHittable || description.frame.maxY > sheetList.frame.maxY - 60 {
            let margin = sheetList.coordinate(withNormalizedOffset: CGVector(dx: 0.02, dy: 0.7))
            margin.press(forDuration: 0.05, thenDragTo: margin.withOffset(CGVector(dx: 0, dy: -300)))
        }
        // The Video is the last line.
        description.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 1)).withOffset(CGVector(dx: 0, dy: -40))
            .tap()
        XCTAssertTrue(
            app.otherElements.matching(NSPredicate(format: "label == %@", "Video")).firstMatch
                .waitForExistence(timeout: 10), "the player")
    }
}
