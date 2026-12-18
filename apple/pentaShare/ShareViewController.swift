import SwiftUI

#if canImport(UIKit)
    import UIKit

    /// The Share extension's principal class: hosts the Save sheet.
    @objc(ShareViewController)
    final class ShareViewController: UIViewController {
        /// Opens the app, then calls `done`: completing the request any sooner cancels the open. An
        /// extension has no `UIApplication.shared`, so it takes the `UIApplication` in the responder chain.
        /// `penta://share` names no Context, so only brings the app forward.
        func openApp(then done: @escaping () -> Void) {
            guard let url = URL(string: "penta://share") else { return done() }
            var responder: UIResponder? = self
            while let current = responder {
                if let application = current as? UIApplication {
                    application.open(url, options: [:]) { _ in done() }
                    return
                }
                responder = current.next
            }
            done()
        }

        override func viewDidLoad() {
            super.viewDidLoad()
            let host = UIHostingController(rootView: root)
            addChild(host)
            host.view.frame = view.bounds
            host.view.autoresizingMask = [.flexibleWidth, .flexibleHeight]
            view.addSubview(host.view)
            host.didMove(toParent: self)
        }
    }
#else
    import AppKit

    @objc(ShareViewController)
    final class ShareViewController: NSViewController {
        /// Opens the app, then calls `done`.
        func openApp(then done: @escaping () -> Void) {
            Task {
                _ = try? await NSWorkspace.shared.open(URL(string: "penta://share")!, configuration: .init())
                done()
            }
        }

        override func loadView() {
            view = NSHostingView(rootView: root)
            preferredContentSize = NSSize(width: 420, height: 320)
        }
    }
#endif

extension ShareViewController {
    @MainActor fileprivate var root: some View {
        ShareRoot(items: extensionContext?.inputItems.compactMap { $0 as? NSExtensionItem } ?? []) {
            [weak extensionContext] in
            extensionContext?.completeRequest(returningItems: nil)
        } openApp: { [weak self] done in
            guard let self else { return done() }
            self.openApp(then: done)
        }
    }
}
