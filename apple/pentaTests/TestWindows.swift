import Testing

#if canImport(UIKit)
    import UIKit
    typealias TestWindow = UIWindow
#else
    import AppKit
    typealias TestWindow = NSWindow
#endif

/// The windows showing the views under test, which a view only holds weakly. They stay until a later
/// test opens one: left on screen, a finished test's views go on drawing and running script, and slow
/// down the tests after them until their waits run out.
@MainActor enum TestWindows {
    private static var test: Test.ID?
    private static var windows: [TestWindow] = []

    static func keep(_ window: TestWindow) {
        let current = Test.current?.id
        if current != test {
            windows.forEach(close)
            windows = []
            test = current
        }
        windows.append(window)
    }

    private static func close(_ window: TestWindow) {
        #if canImport(UIKit)
            window.isHidden = true
            window.rootViewController = nil
            for view in window.subviews { view.removeFromSuperview() }
        #else
            window.orderOut(nil)
            window.contentView = nil
        #endif
    }
}
