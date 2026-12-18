import SwiftUI

#if os(iOS)
    import SafariServices
#endif

extension View {
    /// Web links (`http`, `https`) opened from this view go through `WebLinks.open`.
    func opensWebLinks() -> some View {
        environment(
            \.openURL,
            OpenURLAction { url in
                guard WebLinks.isWeb(url) else { return .systemAction }
                WebLinks.open(url)
                return .handled
            })
    }
}

@MainActor
enum WebLinks {
    static func isWeb(_ url: URL) -> Bool { ["http", "https"].contains(url.scheme?.lowercased()) }

    /// Opens a web page in the app that owns its address (a Universal Link), else in Safari inside
    /// the app on iOS and in the default browser on macOS. Other addresses (`mailto:`) go to the system.
    static func open(_ url: URL) {
        #if os(iOS)
            guard isWeb(url) else { return UIApplication.shared.open(url) }
            UIApplication.shared.open(url, options: [.universalLinksOnly: true]) { opened in
                if !opened { presentSafari(url) }
            }
        #else
            NSWorkspace.shared.open(url)
        #endif
    }

    #if os(iOS)
        /// Over whatever the key window shows on top.
        private static func presentSafari(_ url: URL) {
            let window = UIApplication.shared.connectedScenes
                .compactMap { $0 as? UIWindowScene }
                .flatMap(\.windows)
                .first(where: \.isKeyWindow)
            guard var top = window?.rootViewController else { return }
            while let presented = top.presentedViewController, !presented.isBeingDismissed { top = presented }
            top.present(SFSafariViewController(url: url), animated: true)
        }
    #endif
}
