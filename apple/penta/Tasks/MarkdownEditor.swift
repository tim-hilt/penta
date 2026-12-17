import SwiftUI
import UniformTypeIdentifiers

/// A Description edited in Live Preview (ADR-0028): a TextKit 2 text view whose lines are styled
/// from the core's parse (`MarkdownStyler`), the caret's line raw. The text is exactly what was
/// typed. It grows with its content, so the sheet around it scrolls. Links open on a tap or click,
/// through the `openURL` action (web pages on the page sheet),
/// and pasting takes only the plain text, or a picture or video, which `attachments` keeps. What it
/// refuses (another video format) is told in an alert. While
/// focused it offers ⌘B, ⌘I and ⌘E (`FormatCommands`).
struct MarkdownEditor: View {
    @Binding var text: String
    var placeholder: LocalizedStringKey
    /// Where the Attachments are; without it, pictures can't be attached, pasted or dropped and Attachments
    /// stay raw.
    var attachments: AttachmentSource?
    /// A range of the text to scroll to and select, with the focus; set once the text is there. The
    /// editor sets it back to nil once shown, so that asking for the same range again shows it again.
    var reveal: Binding<NSRange?> = .constant(nil)
    /// The editor lost focus.
    var onBlur: () -> Void = {}
    /// Formats the selection; set while the editor has the focus.
    @State private var formatting: TextFormatter?
    /// Puts what the Attach button picks into the text view.
    @State private var inserter = AttachmentInserter()
    /// What was pasted, dropped or picked was refused.
    @State private var refused = false

    var body: some View {
        VStack(alignment: .trailing, spacing: 0) {
            MarkdownTextRepresentable(
                text: $text, formatting: $formatting, attachments: attachments, inserter: inserter, reveal: reveal,
                onBlur: onBlur, onRefused: { refused = true }
            )
            .focusedSceneValue(\.formatText, formatting)
            .accessibilityLabel(placeholder)
            .overlay(alignment: .topLeading) {
                if text.isEmpty {
                    Text(placeholder).foregroundStyle(.tertiary).allowsHitTesting(false)
                }
            }
            if attachments != nil { AttachButton(inserter: inserter) }
        }
        .alert("Can't attach this file", isPresented: $refused) {
            Button("OK") {}
        } message: {
            Text("Only pictures and MP4 or MOV videos can be attached.")
        }
        .opensWebLinksInApp()
    }
}

/// The keys the core edits for (ADR-0028): Return continues a list, Tab and Shift-Tab indent and
/// outdent its items, and the format shortcuts toggle Inline formatting. An Image pasted or dropped
/// is the same kind of edit, and so is an address pasted over a selection, which makes it a link.
private enum EditKey {
    case newline, indent, outdent
    case toggle(Inline)
    case attachment(reference: String)
    case link(pasted: String)

    /// The edit for the key with `selection` (UTF-16) selected in `text`; none to leave the key to
    /// the text view, as for Tab outside a list.
    func edit(in text: String, selection: NSRange) -> TextEdit? {
        let start = UInt32(clamping: selection.location)
        let end = UInt32(clamping: selection.upperBound)
        switch self {
        case .newline: return returnAt(text: text, start: start, end: end)
        case .indent: return shiftItems(text: text, start: start, end: end, outdent: false)
        case .outdent: return shiftItems(text: text, start: start, end: end, outdent: true)
        case .toggle(let kind): return toggleInline(text: text, start: start, end: end, kind: kind)
        case .attachment(let reference):
            return insertAttachment(text: text, start: start, end: end, reference: reference)
        case .link(let pasted): return pasteLink(text: text, start: start, end: end, pasted: pasted)
        }
    }
}

extension TextEdit {
    fileprivate var replaced: NSRange { NSRange(start, end) }
    fileprivate var selection: NSRange { NSRange(selectionStart, selectionEnd) }
}

/// At least as high as this many lines of text.
private let minimumLines: CGFloat = 3

extension NSTextStorage {
    /// The link at `point` (in the text container) if the character at `index` or the one before is
    /// one and `point` is on it: a tap past the end of a line is not on its last link.
    fileprivate func link(at point: CGPoint, near index: Int, in layout: NSTextLayoutManager?) -> URL? {
        guard let layout, let content = layout.textContentManager else { return nil }
        for i in [index - 1, index] where i >= 0 && i < length {
            guard let url = attribute(.link, at: i, effectiveRange: nil) as? URL,
                let start = content.location(content.documentRange.location, offsetBy: i),
                let end = content.location(start, offsetBy: 1),
                let range = NSTextRange(location: start, end: end)
            else { continue }
            var hit = false
            layout.enumerateTextSegments(in: range, type: .standard, options: []) { _, frame, _, _ in
                hit = hit || frame.contains(point)
                return true
            }
            if hit { return url }
        }
        return nil
    }

    /// The Image drawn at `point` (in the text container) and its frame there.
    fileprivate func image(at point: CGPoint, in layout: NSTextLayoutManager?) -> (NSTextAttachment, CGRect)? {
        guard let layout, let content = layout.textContentManager else { return nil }
        var found: (NSTextAttachment, CGRect)?
        enumerateAttribute(.imageDisplay, in: NSRange(location: 0, length: length)) { value, run, stop in
            guard let attachment = value as? NSTextAttachment,
                let start = content.location(content.documentRange.location, offsetBy: run.location),
                let end = content.location(start, offsetBy: run.length),
                let range = NSTextRange(location: start, end: end)
            else { return }
            layout.enumerateTextSegments(in: range, type: .standard, options: []) { _, frame, _, _ in
                if frame.contains(point) { found = (attachment, frame) }
                return found == nil
            }
            if found != nil { stop.pointee = true }
        }
        return found
    }
}

/// The title of the one entry of an Image's menu.
private let copyImageTitle = String(localized: "Copy Image to Clipboard")

#if canImport(UIKit)
    /// Points per frame to scroll when a finger at `y` is within `margin` of the visible `top` or `bottom`
    /// edge, or beyond it; 0 elsewhere.
    func autoscrollDelta(y: CGFloat, top: CGFloat, bottom: CGFloat, margin: CGFloat = 60) -> CGFloat {
        let maximum: CGFloat = 16
        if y < top + margin { return -maximum * min((top + margin - y) / margin, 1.5) }
        if y > bottom - margin { return maximum * min((y - (bottom - margin)) / margin, 1.5) }
        return 0
    }

    enum SelectionHandle { case start, end }

    /// The selection end a touch at `point` grabs: the one whose caret, `start` or `end`, is within reach
    /// (`reach` points around it, where its handle is drawn), the nearer one if both are.
    func selectionHandle(at point: CGPoint, start: CGRect, end: CGRect, reach: CGFloat = 30) -> SelectionHandle? {
        func distance(_ caret: CGRect) -> CGFloat? {
            let area = caret.insetBy(dx: -reach, dy: -reach)
            guard area.contains(point) else { return nil }
            return hypot(point.x - caret.midX, point.y - caret.midY)
        }
        switch (distance(start), distance(end)) {
        case (let s?, let e?): return s < e ? .start : .end
        case (_?, nil): return .start
        case (nil, _?): return .end
        default: return nil
        }
    }

    /// Scrolls the scroll view around a text view while a selection handle is dragged to its upper or
    /// lower edge, extending the selection with it. UIKit reports the selection only
    /// once the handle is let go, so the drag is told from where the touch began: on a handle.
    @MainActor final class SelectionAutoscroller: NSObject, UIGestureRecognizerDelegate {
        private weak var textView: UITextView?
        private weak var scrollView: UIScrollView?
        private var recognizer: UILongPressGestureRecognizer?
        /// UIKit's own recognizer of the drag, which took the touch over: on iPad it cancels ours
        /// once the handle moves.
        private weak var followed: UIGestureRecognizer?
        private var link: CADisplayLink?
        /// The selection end being dragged.
        private var handle: SelectionHandle?
        /// The selection end that stays while the other is dragged.
        private var anchor = 0
        /// The drag scrolled: the text under the finger moved, which UIKit does not notice.
        private var scrolled = false
        private var finger = CGPoint.zero

        func attach(_ view: UITextView, to scroll: UIScrollView?) {
            guard scroll !== scrollView else { return }
            if let recognizer { scrollView?.removeGestureRecognizer(recognizer) }
            textView = view
            scrollView = scroll
            recognizer = nil
            guard let scroll else { return }
            let press = UILongPressGestureRecognizer(target: self, action: #selector(touched))
            press.minimumPressDuration = 0
            press.allowableMovement = .greatestFiniteMagnitude
            press.cancelsTouchesInView = false
            press.delegate = self
            scroll.addGestureRecognizer(press)
            recognizer = press
        }

        func gestureRecognizer(
            _ recognizer: UIGestureRecognizer, shouldRecognizeSimultaneouslyWith other: UIGestureRecognizer
        ) -> Bool { true }

        /// The handle under `point` (in the window), if the text view shows a selection.
        private func grabbedHandle(at point: CGPoint) -> SelectionHandle? {
            guard let textView, textView.isFirstResponder, let range = textView.selectedTextRange, !range.isEmpty
            else { return nil }
            return selectionHandle(
                at: textView.convert(point, from: nil), start: textView.caretRect(for: range.start),
                end: textView.caretRect(for: range.end))
        }

        /// Follows the text view's recognizer still dragging the handle, if any.
        private func followTextViewDrag() -> Bool {
            guard handle != nil,
                let other = textView?.gestureRecognizers?.first(where: { [.began, .changed].contains($0.state) })
            else { return false }
            other.addTarget(self, action: #selector(touched))
            followed = other
            return true
        }

        @objc private func touched(_ press: UIGestureRecognizer) {
            finger = press.location(in: nil)
            switch press.state {
            case .began where press === recognizer:
                scrolled = false
                handle = grabbedHandle(at: finger)
                guard let handle, let range = textView?.selectedRange else { return }
                anchor = handle == .start ? NSMaxRange(range) : range.location
                link = CADisplayLink(target: self, selector: #selector(tick))
                link?.add(to: .main, forMode: .common)
            case .began, .changed: break
            case .cancelled where press === recognizer && followTextViewDrag(): break
            default:
                followed?.removeTarget(self, action: #selector(touched))
                followed = nil
                link?.invalidate()
                link = nil
                guard handle != nil, scrolled, let scrollView else { return }
                let offset = scrollView.contentOffset
                // After UIKit's own selection, which is from the text under the finger before the scroll.
                DispatchQueue.main.async { [weak self, weak scrollView] in
                    guard let self, let scrollView, !scrollView.isDragging else { return }
                    self.extendSelection(keeping: offset)
                }
            }
        }

        @objc private func tick() {
            guard let scrollView, !scrollView.isDragging else { return }
            let frame = scrollView.convert(scrollView.bounds, to: nil)
            let inset = scrollView.adjustedContentInset
            let delta = autoscrollDelta(y: finger.y, top: frame.minY + inset.top, bottom: frame.maxY - inset.bottom)
            let lowest = -inset.top
            let highest = max(lowest, scrollView.contentSize.height + inset.bottom - scrollView.bounds.height)
            let y = min(max(scrollView.contentOffset.y + delta, lowest), highest)
            guard delta != 0, y != scrollView.contentOffset.y else { return }
            scrolled = true
            extendSelection(keeping: CGPoint(x: scrollView.contentOffset.x, y: y))
        }

        /// Selects from the anchor to the text under the finger at `offset`. The text view's next layout
        /// scrolls its selection's end into view, which would undo the autoscroll: it is done here, and
        /// undone, before the frame is drawn.
        private func extendSelection(keeping offset: CGPoint) {
            guard let textView, let scrollView else { return }
            scrollView.contentOffset = offset
            guard let position = textView.closestPosition(to: textView.convert(finger, from: nil)) else { return }
            let at = textView.offset(from: textView.beginningOfDocument, to: position)
            textView.selectedRange = NSRange(location: min(anchor, at), length: abs(anchor - at))
            textView.layoutIfNeeded()
            scrollView.contentOffset = offset
        }
    }

    final class MarkdownTextView: UITextView {
        /// An edit is going in, whose own line break the delegate must not take for a Return.
        private var isApplying = false
        var attachments: AttachmentSource?
        /// Told when something to attach is refused.
        var onRefused: (() -> Void)?
        /// The text has had a cursor: Attachments go in there, else at the end.
        var hasCursor = false
        /// Lazy: `init(usingTextLayoutManager:)` skips the initial values of stored properties, and a
        /// `let` left nil crashed the first `didMoveToWindow`.
        private(set) lazy var autoscroller = SelectionAutoscroller()

        /// The scroll view the editor grows in.
        private var enclosingScrollView: UIScrollView? {
            // Not the text view itself, which is a scroll view too.
            sequence(first: self as UIView, next: \.superview).dropFirst().first { $0 is UIScrollView }
                as? UIScrollView
        }

        override func didMoveToWindow() {
            super.didMoveToWindow()
            autoscroller.attach(self, to: enclosingScrollView)
        }

        /// Selects `range`, with the focus, and scrolls it to about a third of the way down the view.
        func reveal(_ range: NSRange) {
            becomeFirstResponder()
            selectedRange = range
            guard let scroll = enclosingScrollView,
                let start = position(from: beginningOfDocument, offset: range.location),
                let end = position(from: start, offset: range.length),
                let span = textRange(from: start, to: end)
            else { return }
            let rect = scroll.convert(firstRect(for: span), from: self)
            scroll.scrollRectToVisible(rect.insetBy(dx: 0, dy: -scroll.bounds.height / 3), animated: false)
        }

        override func paste(_ sender: Any?) {
            if attachments != nil, PictureInput.hasAttachmentItems(in: .general) {
                let providers = UIPasteboard.general.itemProviders
                Task { @MainActor in await PictureInput.attachmentItems(of: providers).forEach(insert) }
            } else if let text = UIPasteboard.general.string {
                pasteText(text)
            }
        }

        override func pasteAndMatchStyle(_ sender: Any?) { paste(sender) }

        /// Puts `pasted` at the selection: as a link if it is an address pasted over text.
        private func pasteText(_ pasted: String) {
            if !apply(.link(pasted: pasted)) { insertText(pasted) }
        }

        override func canPerformAction(_ action: Selector, withSender sender: Any?) -> Bool {
            if action == #selector(paste(_:)), attachments != nil, PictureInput.hasAttachmentItems(in: .general) {
                return true
            }
            return super.canPerformAction(action, withSender: sender)
        }

        override func becomeFirstResponder() -> Bool {
            let became = super.becomeFirstResponder()
            if became { hasCursor = true }
            return became
        }

        /// Keeps each of `items`, in order, each on a line of its own at the cursor, else at the end.
        /// Tells if one is refused.
        func insertAttachments(_ items: [AttachmentItem]) {
            if !hasCursor { selectedRange = NSRange(location: text.utf16.count, length: 0) }
            items.forEach(insert)
        }

        /// Keeps `item` and puts its line at the selection.
        func insert(_ item: AttachmentItem) {
            guard let reference = attachments?.add(item) else {
                onRefused?()
                return
            }
            _ = apply(.attachment(reference: reference))
        }

        override func deleteBackward() {
            guard selectedRange.length == 0, let range = BlockRemoval.range(in: text, caret: selectedRange.location),
                let from = position(from: beginningOfDocument, offset: range.location),
                let to = position(from: beginningOfDocument, offset: range.upperBound),
                let span = textRange(from: from, to: to)
            else { return super.deleteBackward() }
            replace(span, withText: "")
        }

        /// Tab and Shift-Tab of a hardware keyboard, which the text view would take as focus keys.
        override func pressesBegan(_ presses: Set<UIPress>, with event: UIPressesEvent?) {
            let tab = presses.first { $0.key?.keyCode == .keyboardTab }
            if let tab, let key = tab.key,
                apply(key.modifierFlags.contains(.shift) ? .outdent : .indent)
            {
                return
            }
            super.pressesBegan(presses, with: event)
        }

        /// Applies the core's edit for `key` as a typed change, so that undo takes it back.
        fileprivate func apply(_ key: EditKey) -> Bool {
            guard !isApplying, let edit = key.edit(in: text, selection: selectedRange),
                let from = position(from: beginningOfDocument, offset: Int(edit.start)),
                let to = position(from: beginningOfDocument, offset: Int(edit.end)),
                let range = textRange(from: from, to: to)
            else { return false }
            isApplying = true
            replace(range, withText: edit.replacement)
            isApplying = false
            selectedRange = edit.selection
            return true
        }
    }

    private struct MarkdownTextRepresentable: UIViewRepresentable {
        @Binding var text: String
        @Binding var formatting: TextFormatter?
        let attachments: AttachmentSource?
        let inserter: AttachmentInserter
        let reveal: Binding<NSRange?>
        let onBlur: () -> Void
        let onRefused: () -> Void

        func makeCoordinator() -> Coordinator { Coordinator(self) }

        func makeUIView(context: Context) -> UITextView {
            let view = MarkdownTextView(usingTextLayoutManager: true)
            let coordinator = context.coordinator
            coordinator.colors = context.environment.palette.textColors
            view.delegate = coordinator
            view.linkTextAttributes = MarkdownStyler.linkAppearance
            view.attachments = attachments
            view.onRefused = onRefused
            inserter.insert = { [weak view] in view?.insertAttachments($0) }
            coordinator.pictures?.onVideoChange = { [weak coordinator, weak view] in
                if let view { coordinator?.redraw(view) }
            }
            if attachments != nil {
                view.addInteraction(UIDropInteraction(delegate: coordinator))
                view.addInteraction(UIContextMenuInteraction(delegate: coordinator))
            }
            (view.textLayoutManager?.textContentManager as? NSTextContentStorage)?.delegate = coordinator.display
            view.backgroundColor = .clear
            view.isScrollEnabled = false
            view.textContainerInset = .zero
            view.textContainer.lineFragmentPadding = 0
            view.smartDashesType = .no
            view.smartQuotesType = .no
            view.typingAttributes = MarkdownStyler.baseAttributes(coordinator.colors)
            let tap = UITapGestureRecognizer(target: coordinator, action: #selector(Coordinator.tapped))
            tap.delegate = coordinator
            tap.cancelsTouchesInView = false
            view.addGestureRecognizer(tap)
            return view
        }

        func updateUIView(_ view: UITextView, context: Context) {
            context.coordinator.parent = self
            context.coordinator.openURL = context.environment.openURL
            let colors = context.environment.palette.textColors
            if colors != context.coordinator.colors {
                context.coordinator.colors = colors
                context.coordinator.restyle(view)
            }
            if view.text != text {
                context.coordinator.isUpdating = true
                view.text = text
                context.coordinator.isUpdating = false
                context.coordinator.restyle(view)
            }
            context.coordinator.reveal(reveal, in: view)
        }

        func sizeThatFits(_ proposal: ProposedViewSize, uiView: UITextView, context: Context) -> CGSize? {
            let width = proposal.width ?? 320
            let fitted = uiView.sizeThatFits(CGSize(width: width, height: .greatestFiniteMagnitude))
            return CGSize(width: width, height: max(fitted.height, MarkdownStyler.baseFont.lineHeight * minimumLines))
        }

        final class Coordinator: NSObject, UITextViewDelegate, UIGestureRecognizerDelegate, UIDropInteractionDelegate,
            UIContextMenuInteractionDelegate
        {
            var parent: MarkdownTextRepresentable
            let display = MarkerDisplay()
            let pictures: ImageAttachments?
            var isUpdating = false
            private var isStyling = false
            /// Shows the range `reveal` asks for after the layout that follows this update, and clears the ask.
            func reveal(_ reveal: Binding<NSRange?>, in view: UITextView) {
                guard let range = reveal.wrappedValue, NSMaxRange(range) <= view.text.utf16.count else { return }
                DispatchQueue.main.async { [weak view] in
                    reveal.wrappedValue = nil
                    (view as? MarkdownTextView)?.reveal(range)
                }
            }

            private var preview = LivePreview()
            /// What the text is styled with; the Theme's, set by the view's updates.
            var colors = TextColors.system
            /// Opens a tapped link; the environment's.
            var openURL = OpenURLAction { _ in .systemAction }
            /// The link under the touch that is going on, as it was drawn when the touch began.
            private var touched: URL?
            /// The Video under the touch that is going on, with the selection and focus it found.
            private var touchedVideo: (url: URL, selection: NSRange, focused: Bool)?
            /// Where the Image is whose menu is open, to lift it alone.
            private var menuImageFrame: CGRect?

            init(_ parent: MarkdownTextRepresentable) {
                self.parent = parent
                pictures = parent.attachments.map(ImageAttachments.init)
            }

            /// An Image's menu, on a long press or a secondary click on it; none elsewhere.
            func contextMenuInteraction(
                _ interaction: UIContextMenuInteraction, configurationForMenuAtLocation location: CGPoint
            ) -> UIContextMenuConfiguration? {
                guard let view = interaction.view as? UITextView, let pictures,
                    let (attachment, frame) = view.textStorage.image(at: location, in: view.textLayoutManager),
                    !(attachment is VideoAttachment)
                else { return nil }
                menuImageFrame = frame
                return UIContextMenuConfiguration(actionProvider: { _ in
                    UIMenu(children: [
                        UIAction(title: copyImageTitle, image: UIImage(systemName: "doc.on.doc")) { _ in
                            pictures.copy(attachment)
                        }
                    ])
                })
            }

            func contextMenuInteraction(
                _ interaction: UIContextMenuInteraction, configuration: UIContextMenuConfiguration,
                highlightPreviewForItemWithIdentifier identifier: any NSCopying
            ) -> UITargetedPreview? {
                guard let view = interaction.view, let frame = menuImageFrame else { return nil }
                let parameters = UIPreviewParameters()
                parameters.visiblePath = UIBezierPath(roundedRect: frame, cornerRadius: 6)
                return UITargetedPreview(view: view, parameters: parameters)
            }

            func dropInteraction(_ interaction: UIDropInteraction, canHandle session: any UIDropSession) -> Bool {
                session.hasItemsConforming(toTypeIdentifiers: [UTType.image.identifier, UTType.movie.identifier])
            }

            func dropInteraction(
                _ interaction: UIDropInteraction, sessionDidUpdate session: any UIDropSession
            ) -> UIDropProposal {
                UIDropProposal(operation: .copy)
            }

            func dropInteraction(_ interaction: UIDropInteraction, performDrop session: any UIDropSession) {
                guard let view = interaction.view as? MarkdownTextView else { return }
                let point = session.location(in: view)
                let providers = session.items.map(\.itemProvider)
                Task { @MainActor in
                    for item in await PictureInput.attachmentItems(of: providers) {
                        if let position = view.closestPosition(to: point) {
                            view.selectedRange = NSRange(
                                location: view.offset(from: view.beginningOfDocument, to: position), length: 0)
                        }
                        view.insert(item)
                    }
                }
            }

            /// Styles the text again though neither it nor the caret changed, for a Video's frame.
            func redraw(_ view: UITextView) {
                preview = LivePreview()
                restyle(view)
            }

            func restyle(_ view: UITextView) {
                guard !isStyling, !isUpdating, view.markedTextRange == nil else { return }
                isStyling = true
                preview.style(
                    view.textStorage, caret: view.isFirstResponder ? view.selectedRange.location : nil,
                    images: pictures, colors: colors)
                view.typingAttributes = MarkdownStyler.baseAttributes(colors)
                isStyling = false
            }

            func textView(_ view: UITextView, shouldChangeTextIn range: NSRange, replacementText text: String) -> Bool {
                guard text == "\n", let view = view as? MarkdownTextView else { return true }
                return !view.apply(.newline)
            }

            func textViewDidChange(_ view: UITextView) {
                parent.text = view.text
                restyle(view)
            }

            func textViewDidChangeSelection(_ view: UITextView) { restyle(view) }

            func textViewDidBeginEditing(_ view: UITextView) {
                parent.formatting = (view as? MarkdownTextView).map(formatter)
                restyle(view)
            }

            func textViewDidEndEditing(_ view: UITextView) {
                parent.formatting = nil
                restyle(view)
                parent.onBlur()
            }

            func gestureRecognizer(_ recognizer: UIGestureRecognizer, shouldReceive touch: UITouch) -> Bool {
                touched = nil
                touchedVideo = nil
                if let view = recognizer.view as? UITextView {
                    let point = touch.location(in: view)
                    if case (let video as VideoAttachment, _)? = view.textStorage.image(
                        at: point, in: view.textLayoutManager)
                    {
                        touchedVideo = (video.url, view.selectedRange, view.isFirstResponder)
                    }
                    if let position = view.closestPosition(to: point) {
                        let index = view.offset(from: view.beginningOfDocument, to: position)
                        touched = view.textStorage.link(at: point, near: index, in: view.textLayoutManager)
                    }
                }
                return true
            }

            func gestureRecognizer(
                _ recognizer: UIGestureRecognizer, shouldRecognizeSimultaneouslyWith other: UIGestureRecognizer
            ) -> Bool { true }

            @objc func tapped(_ tap: UITapGestureRecognizer) {
                if let touched { openURL(touched) }
                touched = nil
                guard let (url, selection, focused) = touchedVideo, let view = tap.view as? UITextView else { return }
                touchedVideo = nil
                VideoPlayer.play(url, from: view)
                // The tap only plays: after UIKit's own handling of it, the caret is back where it was.
                DispatchQueue.main.async {
                    if focused { view.selectedRange = selection } else { view.resignFirstResponder() }
                }
            }
        }
    }
#else
    final class MarkdownTextView: NSTextView {
        /// Tells whether the view has the focus.
        var onFocusChange: ((Bool) -> Void)?
        var attachments: AttachmentSource?
        /// Told when something to attach is refused.
        var onRefused: (() -> Void)?
        /// The text has had a cursor: Attachments go in there, else at the end.
        var hasCursor = false
        /// What draws the Images, for their menu.
        var pictures: ImageAttachments?

        override func paste(_ sender: Any?) {
            if attachments != nil, PictureInput.hasAttachmentItems(in: .general) {
                insert(PictureInput.attachmentItems(in: .general))
            } else {
                pasteAsPlainText(sender)
            }
        }

        /// Paste and Match Style, and what Paste does: an address pasted over text makes it a link.
        override func pasteAsPlainText(_ sender: Any?) {
            if let pasted = NSPasteboard.general.string(forType: .string), apply(.link(pasted: pasted)) { return }
            super.pasteAsPlainText(sender)
        }

        /// Keeps each of `items`, in order, each on a line of its own at the cursor, else at the end.
        /// Tells if one is refused.
        func insertAttachments(_ items: [AttachmentItem]) {
            if !hasCursor { setSelectedRange(NSRange(location: string.utf16.count, length: 0)) }
            insert(items)
        }

        /// Keeps each of `items` and puts its line at the selection.
        private func insert(_ items: [AttachmentItem]) {
            for item in items {
                guard let reference = attachments?.add(item) else {
                    onRefused?()
                    continue
                }
                _ = apply(.attachment(reference: reference))
            }
        }

        private func takesDrop(_ sender: any NSDraggingInfo) -> Bool {
            attachments != nil && PictureInput.hasAttachmentItems(in: sender.draggingPasteboard)
        }

        override func draggingEntered(_ sender: any NSDraggingInfo) -> NSDragOperation {
            takesDrop(sender) ? .copy : super.draggingEntered(sender)
        }

        override func draggingUpdated(_ sender: any NSDraggingInfo) -> NSDragOperation {
            takesDrop(sender) ? .copy : super.draggingUpdated(sender)
        }

        override func performDragOperation(_ sender: any NSDraggingInfo) -> Bool {
            guard takesDrop(sender) else { return super.performDragOperation(sender) }
            let index = characterIndexForInsertion(at: convert(sender.draggingLocation, from: nil))
            setSelectedRange(NSRange(location: index, length: 0))
            insert(PictureInput.attachmentItems(in: sender.draggingPasteboard))
            return true
        }

        override func becomeFirstResponder() -> Bool {
            let became = super.becomeFirstResponder()
            if became {
                hasCursor = true
                onFocusChange?(true)
            }
            return became
        }

        override func resignFirstResponder() -> Bool {
            let resigned = super.resignFirstResponder()
            if resigned { onFocusChange?(false) }
            return resigned
        }

        /// Selects `range`, with the focus, and scrolls it into view.
        func reveal(_ range: NSRange) {
            window?.makeFirstResponder(self)
            setSelectedRange(range)
            scrollRangeToVisible(range)
        }

        override func deleteBackward(_ sender: Any?) {
            let selection = selectedRange()
            guard selection.length == 0, let range = BlockRemoval.range(in: string, caret: selection.location)
            else { return super.deleteBackward(sender) }
            insertText("", replacementRange: range)
        }

        /// Applies the core's edit for `key` as a typed change, so that undo takes it back.
        fileprivate func apply(_ key: EditKey) -> Bool {
            guard let edit = key.edit(in: string, selection: selectedRange()) else { return false }
            insertText(edit.replacement, replacementRange: edit.replaced)
            setSelectedRange(edit.selection)
            return true
        }

        /// Where `event` is, in the text container.
        private func containerPoint(of event: NSEvent) -> CGPoint {
            let point = convert(event.locationInWindow, from: nil)
            return CGPoint(x: point.x - textContainerOrigin.x, y: point.y - textContainerOrigin.y)
        }

        /// An Image's menu on a right click on it; the text's elsewhere.
        override func menu(for event: NSEvent) -> NSMenu? {
            guard pictures != nil,
                let (attachment, _) = textStorage?.image(at: containerPoint(of: event), in: textLayoutManager),
                !(attachment is VideoAttachment)
            else { return super.menu(for: event) }
            let item = NSMenuItem(title: copyImageTitle, action: #selector(copyImage(_:)), keyEquivalent: "")
            item.target = self
            item.representedObject = attachment
            let menu = NSMenu()
            menu.addItem(item)
            return menu
        }

        @objc private func copyImage(_ item: NSMenuItem) {
            guard let attachment = item.representedObject as? NSTextAttachment else { return }
            pictures?.copy(attachment)
        }

        /// Opens a clicked link.
        var onOpen: (URL) -> Void = { _ in }

        override func updateTrackingAreas() {
            super.updateTrackingAreas()
            trackingAreas.filter { $0.owner === self }.forEach(removeTrackingArea)
            addTrackingArea(
                NSTrackingArea(rect: .zero, options: [.mouseMoved, .activeInKeyWindow, .inVisibleRect], owner: self))
        }

        /// The pointing hand over a link.
        override func mouseMoved(with event: NSEvent) {
            super.mouseMoved(with: event)
            let point = convert(event.locationInWindow, from: nil)
            let index = characterIndexForInsertion(at: point)
            if textStorage?.link(at: containerPoint(of: event), near: index, in: textLayoutManager) != nil {
                NSCursor.pointingHand.set()
            }
        }

        override func mouseDown(with event: NSEvent) {
            let point = convert(event.locationInWindow, from: nil)
            let index = characterIndexForInsertion(at: point)
            let inContainer = containerPoint(of: event)
            if let url = textStorage?.link(at: inContainer, near: index, in: textLayoutManager) {
                onOpen(url)
                return
            }
            if case (let video as VideoAttachment, _)? = textStorage?.image(at: inContainer, in: textLayoutManager) {
                VideoPlayer.play(video.url)
                return
            }
            super.mouseDown(with: event)
        }
    }

    private struct MarkdownTextRepresentable: NSViewRepresentable {
        @Binding var text: String
        @Binding var formatting: TextFormatter?
        let attachments: AttachmentSource?
        let inserter: AttachmentInserter
        let reveal: Binding<NSRange?>
        let onBlur: () -> Void
        let onRefused: () -> Void

        func makeCoordinator() -> Coordinator { Coordinator(self) }

        func makeNSView(context: Context) -> NSTextView {
            let view = MarkdownTextView(usingTextLayoutManager: true)
            let coordinator = context.coordinator
            coordinator.colors = context.environment.palette.textColors
            view.delegate = coordinator
            view.linkTextAttributes = MarkdownStyler.linkAppearance
            view.onOpen = { [unowned coordinator] in coordinator.openURL($0) }
            view.attachments = attachments
            view.onRefused = onRefused
            view.pictures = coordinator.pictures
            inserter.insert = { [weak view] in view?.insertAttachments($0) }
            coordinator.pictures?.onVideoChange = { [weak coordinator, weak view] in
                if let view { coordinator?.redraw(view) }
            }
            if attachments != nil {
                view.registerForDraggedTypes(view.registeredDraggedTypes + PictureInput.droppedTypes)
            }
            view.onFocusChange = { [unowned coordinator, weak view] focused in
                coordinator.parent.formatting = focused ? view.map(formatter) : nil
            }
            (view.textLayoutManager?.textContentManager as? NSTextContentStorage)?.delegate = coordinator.display
            view.drawsBackground = false
            view.isVerticallyResizable = false
            view.isHorizontallyResizable = false
            view.textContainerInset = .zero
            view.textContainer?.lineFragmentPadding = 0
            view.textContainer?.widthTracksTextView = true
            view.allowsUndo = true
            view.isAutomaticQuoteSubstitutionEnabled = false
            view.isAutomaticDashSubstitutionEnabled = false
            view.isAutomaticTextReplacementEnabled = false
            view.importsGraphics = false
            view.typingAttributes = MarkdownStyler.baseAttributes(coordinator.colors)
            return view
        }

        func updateNSView(_ view: NSTextView, context: Context) {
            context.coordinator.parent = self
            context.coordinator.openURL = context.environment.openURL
            let colors = context.environment.palette.textColors
            if colors != context.coordinator.colors {
                context.coordinator.colors = colors
                context.coordinator.restyle(view)
            }
            if view.string != text {
                context.coordinator.isUpdating = true
                view.string = text
                context.coordinator.isUpdating = false
                context.coordinator.restyle(view)
            }
            context.coordinator.reveal(reveal, in: view)
        }

        func sizeThatFits(_ proposal: ProposedViewSize, nsView: NSTextView, context: Context) -> CGSize? {
            let width = proposal.width ?? 320
            nsView.textContainer?.size = CGSize(width: width, height: .greatestFiniteMagnitude)
            guard let layout = nsView.textLayoutManager else { return nil }
            layout.ensureLayout(for: layout.documentRange)
            let height = layout.usageBoundsForTextContainer.height
            return CGSize(
                width: width, height: max(height, MarkdownStyler.baseFont.boundingRectForFont.height * minimumLines))
        }

        @MainActor final class Coordinator: NSObject, NSTextViewDelegate {
            var parent: MarkdownTextRepresentable
            let display = MarkerDisplay()
            let pictures: ImageAttachments?
            var isUpdating = false
            private var isStyling = false
            /// Shows the range `reveal` asks for after the layout that follows this update, and clears the ask.
            func reveal(_ reveal: Binding<NSRange?>, in view: NSTextView) {
                guard let range = reveal.wrappedValue, NSMaxRange(range) <= view.string.utf16.count else { return }
                DispatchQueue.main.async { [weak view] in
                    reveal.wrappedValue = nil
                    (view as? MarkdownTextView)?.reveal(range)
                }
            }

            private var preview = LivePreview()
            /// What the text is styled with; the Theme's, set by the view's updates.
            var colors = TextColors.system
            /// Opens a clicked link; the environment's.
            var openURL = OpenURLAction { _ in .systemAction }
            private var isEditing = false

            init(_ parent: MarkdownTextRepresentable) {
                self.parent = parent
                pictures = parent.attachments.map(ImageAttachments.init)
            }

            /// Styles the text again though neither it nor the caret changed, for a Video's frame.
            func redraw(_ view: NSTextView) {
                preview = LivePreview()
                restyle(view)
            }

            func restyle(_ view: NSTextView) {
                guard !isStyling, !isUpdating, !view.hasMarkedText(), let storage = view.textStorage else { return }
                isStyling = true
                preview.style(
                    storage, caret: isEditing ? view.selectedRange().location : nil, images: pictures,
                    colors: colors)
                view.typingAttributes = MarkdownStyler.baseAttributes(colors)
                isStyling = false
            }

            func textView(_ view: NSTextView, doCommandBy selector: Selector) -> Bool {
                let key: EditKey
                switch selector {
                case #selector(NSResponder.insertNewline(_:)): key = .newline
                case #selector(NSResponder.insertTab(_:)): key = .indent
                case #selector(NSResponder.insertBacktab(_:)): key = .outdent
                default: return false
                }
                return (view as? MarkdownTextView)?.apply(key) ?? false
            }

            func textDidChange(_ notification: Notification) {
                guard let view = notification.object as? NSTextView else { return }
                parent.text = view.string
                restyle(view)
            }

            func textViewDidChangeSelection(_ notification: Notification) {
                guard let view = notification.object as? NSTextView else { return }
                isEditing = view.window?.firstResponder === view
                restyle(view)
            }

            func textDidEndEditing(_ notification: Notification) {
                isEditing = false
                if let view = notification.object as? NSTextView { restyle(view) }
                parent.onBlur()
            }
        }
    }
#endif

/// What formats the selection of `view`, for `FormatCommands`.
private func formatter(for view: MarkdownTextView) -> TextFormatter {
    TextFormatter(field: ObjectIdentifier(view)) { [weak view] kind in
        MainActor.assumeIsolated { _ = view?.apply(.toggle(kind)) }
    }
}
