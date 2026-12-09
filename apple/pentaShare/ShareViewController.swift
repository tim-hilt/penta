import SwiftUI

#if canImport(UIKit)
    import UIKit

    /// The Share extension's principal class: hosts the Save sheet.
    @objc(ShareViewController)
    final class ShareViewController: UIViewController {
        /// Opens the app: an extension has no `UIApplication.shared`, so the URL goes to the first
        /// responder that opens URLs. `penta://share` names no Context, so only brings the app forward.
        func openApp() {
            let selector = sel_registerName("openURL:")
            var responder: UIResponder? = self
            while let current = responder {
                if current is UIApplication { _ = current.perform(selector, with: URL(string: "penta://share")) }
                responder = current.next
            }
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
        } openApp: { [weak self] in
            #if canImport(UIKit)
                self?.openApp()
            #endif
        }
    }
}
