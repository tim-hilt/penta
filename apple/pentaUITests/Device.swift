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
@MainActor func showSidebar(_ app: XCUIApplication) throws {
    // Its identifier is "ToggleSideBar" in the tab bar and "ToggleSidebar" in the sidebar.
    let toggle = app.buttons.matching(NSPredicate(format: "identifier ==[c] 'ToggleSidebar'")).firstMatch
    try XCTSkipUnless(toggle.waitForExistence(timeout: 5), "no sidebar to unfold")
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
