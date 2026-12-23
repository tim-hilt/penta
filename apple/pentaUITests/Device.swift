import XCTest

/// Whether the UI tests run on an iPhone. Never on a Mac, where they build for `WindowsUITests`.
@MainActor var isPhone: Bool {
    #if os(iOS)
        UIDevice.current.userInterfaceIdiom == .phone
    #else
        false
    #endif
}

/// Unfolds the sidebar of an iPad, which starts folded.
@MainActor func showSidebar(_ app: XCUIApplication) {
    // Its identifier is "ToggleSideBar" in the tab bar and "ToggleSidebar" in the sidebar.
    let toggle = app.buttons.matching(NSPredicate(format: "identifier ==[c] 'ToggleSidebar'")).firstMatch
    XCTAssertTrue(toggle.waitForExistence(timeout: 5), "no sidebar to unfold")
    toggle.tap()
}

/// Whether `app`'s Window is compact, as an iPhone's; never on a Mac.
@MainActor func isCompact(_ app: XCUIApplication) -> Bool {
    #if os(iOS)
        app.windows.firstMatch.horizontalSizeClass == .compact
    #else
        false
    #endif
}

/// Taps the Context's tab `name`: in the tab bar of an iPhone, among the top tabs of an iPad, in the
/// sidebar of a Mac.
@MainActor func openContextTab(_ name: String, in app: XCUIApplication) {
    #if os(iOS)
        // The iPad's top tabs are plain buttons, not in `tabBars`.
        let tab = isPhone ? app.tabBars.buttons[name] : app.buttons[name].firstMatch
    #else
        let tab = app.cells.staticTexts[name]
    #endif
    XCTAssertTrue(tab.waitForExistence(timeout: 10), name)
    tab.tap()
}

/// Types "@" on the software keyboard, whose punctuation sits behind "more". An iPad's has one at
/// each end of a row, so the first is tapped. Leaves the letters showing again.
@MainActor func typeAt(in app: XCUIApplication) {
    app.keys["more"].firstMatch.tap()
    app.keys["@"].tap()
    app.keys["more"].firstMatch.tap()
}

/// Whether the Delete `dialog` is at `target`, the row, cell or card it asks about: it touches or overlaps it, on any
/// side. An iPhone's sheet sits above or below the row, an iPad's popover beside it.
@MainActor func isDialog(_ dialog: XCUIElement, at target: XCUIElement) -> Bool {
    dialog.frame.intersects(target.frame.insetBy(dx: -30, dy: -30))
}
