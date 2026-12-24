import Foundation

#if canImport(UIKit)
    import UIKit
#else
    import AppKit
#endif

/// The Comment icons beside an Article's text, one small view each, in the text view so they scroll
/// with it. They take no touches: the Reader's tap finds them with `note(at:)`.
@MainActor final class NoteIcons {
    /// Side of an icon, about a line of text.
    static let size: CGFloat = 12

    private var shown: [(note: MarkupNote, view: IconView)] = []

    /// Shows `notes`, each on the line of its offset: in `host`, right of the text, which ends at
    /// `textEnd`. `rect` gives where the offset's first line is.
    func show(_ notes: [MarkupNote], in host: PlatformView, textEnd: CGFloat, rect: (Int) -> CGRect?) {
        if shown.map(\.note) != notes {
            for icon in shown { icon.view.removeFromSuperview() }
            shown = notes.map { note in
                let view = IconView()
                view.color = RGB(Double(note.color.r) / 255, Double(note.color.g) / 255, Double(note.color.b) / 255)
                host.addSubview(view)
                return (note, view)
            }
        }
        let side = Self.size
        let x = min(textEnd + 4, host.bounds.width - side - 2)
        for (note, view) in shown {
            guard let line = rect(note.offset) else {
                view.isHidden = true
                continue
            }
            view.isHidden = false
            view.frame = CGRect(x: x, y: line.midY - side / 2, width: side, height: side)
        }
    }

    /// The Comment whose icon is at `point` of the host, the newest where several overlap.
    func note(at point: CGPoint) -> MarkupNote? {
        shown.last { !$0.view.isHidden && $0.view.frame.insetBy(dx: -6, dy: -6).contains(point) }?.note
    }

    private final class IconView: PlatformView {
        var color = RGB(0, 0, 0)

        init() {
            super.init(frame: .zero)
            #if canImport(UIKit)
                isOpaque = false
                isUserInteractionEnabled = false
            #endif
        }

        @available(*, unavailable)
        required init?(coder: NSCoder) { fatalError("init(coder:) is not supported") }

        #if canImport(UIKit)
            override func draw(_ rect: CGRect) {
                guard let context = UIGraphicsGetCurrentContext() else { return }
                CommentIconsView.paint(bounds, color, in: context)
            }
        #else
            override func hitTest(_ point: NSPoint) -> NSView? { nil }
            override func draw(_ rect: NSRect) {
                guard let context = NSGraphicsContext.current?.cgContext else { return }
                CommentIconsView.paint(bounds, color, in: context)
            }
        #endif
    }
}
