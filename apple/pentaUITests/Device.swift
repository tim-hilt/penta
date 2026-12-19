import XCTest

/// Whether the UI tests run on an iPhone. Never on a Mac, where they build for `WindowsUITests`.
@MainActor var isPhone: Bool {
    #if os(iOS)
        UIDevice.current.userInterfaceIdiom == .phone
    #else
        false
    #endif
}

/// Whether `app`'s Window is compact, as an iPhone's; never on a Mac.
@MainActor func isCompact(_ app: XCUIApplication) -> Bool {
    #if os(iOS)
        app.windows.firstMatch.horizontalSizeClass == .compact
    #else
        false
    #endif
}
