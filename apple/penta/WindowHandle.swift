import SwiftUI

/// The platform window hosting a view, to bring forward.
@MainActor
final class WindowHandle {
    fileprivate weak var view: PlatformView?

    func bringToFront() {
        #if os(macOS)
            view?.window?.makeKeyAndOrderFront(nil)
        #else
            guard let session = view?.window?.windowScene?.session else { return }
            UIApplication.shared.requestSceneSessionActivation(session, userActivity: nil, options: nil)
        #endif
    }
}

#if os(macOS)
    private struct WindowAnchor: NSViewRepresentable {
        let handle: WindowHandle
        func makeNSView(context: Context) -> NSView {
            let view = NSView()
            handle.view = view
            return view
        }
        func updateNSView(_ view: NSView, context: Context) {}
    }
#else
    private struct WindowAnchor: UIViewRepresentable {
        let handle: WindowHandle
        func makeUIView(context: Context) -> UIView {
            let view = UIView()
            handle.view = view
            return view
        }
        func updateUIView(_ view: UIView, context: Context) {}
    }
#endif

extension View {
    /// Lets `handle` bring this view's window to the front.
    func windowHandle(_ handle: WindowHandle) -> some View { background(WindowAnchor(handle: handle)) }
}
