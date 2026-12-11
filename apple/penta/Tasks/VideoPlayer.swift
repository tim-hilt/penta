import AVKit
import SwiftUI

/// Plays a Video full screen with the system's own controls, which close it as they do anywhere.
@MainActor enum VideoPlayer {
    #if canImport(UIKit)
        /// Presents the player over the topmost view controller of `view`'s window.
        static func play(_ url: URL, from view: UIView) {
            guard var top = view.window?.rootViewController else { return }
            while let presented = top.presentedViewController { top = presented }
            // Sound even with the silent switch on, as in any player.
            try? AVAudioSession.sharedInstance().setCategory(.playback)
            let controller = AVPlayerViewController()
            controller.player = AVPlayer(url: url)
            controller.modalPresentationStyle = .fullScreen
            top.present(controller, animated: true) { controller.player?.play() }
        }
    #else
        /// The window that plays, until it is closed.
        private static var window: NSWindow?
        private static let closing = Closing()

        /// Opens a window with the player, full screen.
        static func play(_ url: URL) {
            let player = AVPlayerView()
            player.player = AVPlayer(url: url)
            player.controlsStyle = .floating
            let window = NSWindow(
                contentRect: NSRect(x: 0, y: 0, width: 960, height: 540),
                styleMask: [.titled, .closable, .resizable], backing: .buffered, defer: false)
            window.contentView = player
            window.title = url.lastPathComponent
            window.isReleasedWhenClosed = false
            window.delegate = closing
            window.center()
            window.makeKeyAndOrderFront(nil)
            window.toggleFullScreen(nil)
            player.player?.play()
            Self.window = window
        }

        private final class Closing: NSObject, NSWindowDelegate {
            func windowWillClose(_ notification: Notification) {
                MainActor.assumeIsolated {
                    (VideoPlayer.window?.contentView as? AVPlayerView)?.player?.pause()
                    VideoPlayer.window = nil
                }
            }
        }
    #endif
}
