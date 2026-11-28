import SwiftUI

/// The Reader: a Bookmark's Article, read-only, in the Markdown styling of ADR-0028 with every
/// marker hidden, in the app's Appearance. Links open in the browser, and so does Open Page. It
/// reopens where the user left off (Reading Progress, saved whenever the Reader rests) and has
/// Immersive Mode: a tap hides everything but the Article, on macOS full screen does. Selecting text
/// offers Highlight, in the Default Highlight Color, and Comment, on the spot; a tap on either opens
/// the Books' popover to recolor, comment on or remove it. Find (the magnifier, ⌘F on the Mac) is
/// Article Search: a bar at the bottom marks every match in the Article and Jumps between them.
/// The text view scrolls itself, so only the text on screen and near it is laid out and drawn.
struct ArticleReader: View {
    @Environment(BookmarksModel.self) private var model
    @Environment(LibraryModel.self) private var library
    @Environment(\.openURL) private var openURL
    @Environment(\.scenePhase) private var scenePhase
    let id: String

    @State private var layout = ArticleLayout()
    @State private var isImmersive = false
    @State private var markdown: String?
    @State private var markup = ArticleMarkup(highlights: [], pageComments: [])
    @State private var editing: MarkupEdit?
    @State private var isFinding = false
    @State private var query = ""
    @State private var matches: [NSRange] = []
    /// The index in `matches` of the match the Reader last Jumped to.
    @State private var current = 0

    private var bookmark: Bookmark? { model.bookmarks.first { $0.id == id } }

    var body: some View {
        Group {
            if let markdown {
                // The text scrolls under the bars, so the view fills the screen.
                ArticleText(
                    id: id, markdown: markdown, layout: layout,
                    images: ImageSource(add: { _ in nil }, read: { model.image($0, of: id) }),
                    markup: markup, found: isFinding ? FoundText(ranges: matches, current: current) : FoundText(),
                    actions: MarkupActions(highlight: highlight, comment: comment, tap: tapped, rest: saveProgress)
                )
                .ignoresSafeArea(.container, edges: .vertical)
                .popover(item: $editing, attachmentAnchor: .rect(.rect(editing?.rect ?? .zero))) { edit in
                    popover(edit)
                }
            }
        }
        .onAppear {
            markdown = bookmark.flatMap(model.article(of:))
            markup = model.markup(of: id)
            layout.open(at: bookmark?.progress.map { Int($0.offset) })
            if let launched = model.launchFind {
                model.launchFind = nil
                query = launched
                isFinding = true
            }
        }
        .safeAreaInset(edge: .bottom) {
            if isFinding {
                FindBar(query: $query, count: matches.count, current: current, jump: jump) { isFinding = false }
            }
        }
        .onChange(of: query) { find() }
        .onChange(of: isFinding) { if !isFinding { query = "" } }
        .onDisappear { saveProgress() }
        .onChange(of: scenePhase) { if scenePhase == .background { saveProgress() } }
        .navigationTitle(bookmark?.title ?? "")
        .toolbar {
            if let url = bookmark.flatMap({ URL(string: $0.address) }) {
                Button("Open Page", systemImage: "safari") { openURL(url) }
            }
            Button("Find in Article", systemImage: "magnifyingglass") { isFinding.toggle() }
                .keyboardShortcut("f")
                .accessibilityIdentifier("article-find")
            Button("Details", systemImage: "info.circle") { model.detailsID = id }
                .accessibilityIdentifier("bookmark-details")
        }
        #if os(iOS)
            .navigationBarTitleDisplayMode(.inline)
            .toolbarVisibility(isImmersive ? .hidden : .automatic, for: .navigationBar)
            .statusBarHidden(isImmersive)
            // Hiding system overlays also lets the home indicator fade.
            .persistentSystemOverlays(isImmersive ? .hidden : .automatic)
            .animation(.default, value: isImmersive)
        #else
            .onAppear { isImmersive = NSApp.keyWindow?.styleMask.contains(.fullScreen) ?? false }
            .onReceive(NotificationCenter.default.publisher(for: NSWindow.didEnterFullScreenNotification)) { _ in
                isImmersive = true
            }
            .onReceive(NotificationCenter.default.publisher(for: NSWindow.didExitFullScreenNotification)) { _ in
                isImmersive = false
            }
            .windowToolbarFullScreenVisibility(.onHover)
        #endif
        .bookmarkDetailsSheet(isInFront: true)
        .accessibilityIdentifier("article-reader")
    }

    /// Searches the Article for `query` and Jumps to the first match.
    private func find() {
        matches = model.searchArticle(query, in: id)
        current = 0
        scroll(toMatch: 0)
    }

    /// Jumps to the next match, the previous one for -1, going around at either end.
    private func jump(_ step: Int) {
        guard !matches.isEmpty else { return }
        current = (current + step + matches.count) % matches.count
        scroll(toMatch: current)
    }

    private func scroll(toMatch index: Int) {
        guard matches.indices.contains(index) else { return }
        layout.scroll(toOffset: matches[index].location, below: 40)
    }

    private func saveProgress() {
        guard let offset = layout.offsetToSave() else { return }
        model.saveProgress(id: id, offset: offset)
    }

    private func highlight(_ range: NSRange) {
        guard let markdown,
            model.highlight(range, of: markdown, in: id, color: library.defaultHighlightColor.rgb) != nil
        else { return }
        markup = model.markup(of: id)
    }

    /// Puts a Comment on the spot, and opens it for typing.
    private func comment(at offset: Int) {
        guard let markdown, let added = model.commentSpot(at: offset, in: id) else { return }
        markup = model.markup(of: id)
        let length = markdown.utf16.count
        let character = NSRange(location: max(0, min(offset, length - 1)), length: 1)
        open(.comment(added.id), over: character, startsEditing: true)
    }

    /// A tap at `point` in the text: on Markup it opens it, elsewhere it is Immersive Mode's.
    private func tapped(at point: CGPoint) {
        let length = markdown?.utf16.count ?? 0
        let offset = layout.offset(at: point)
        if let offset, let target = markup.target(at: offset, length: length),
            let range = markup.range(of: target, length: length)
        {
            open(target, over: range)
        } else {
            #if os(macOS)
                // Clicks on the text are for selecting it; those beside it are Immersive Mode's.
                guard offset == nil else { return }
            #endif
            isImmersive.toggle()
        }
    }

    private func open(_ target: MarkupTarget, over range: NSRange, startsEditing: Bool = false) {
        editing = MarkupEdit(
            target: target, rect: layout.rect(of: range).map(layout.visible) ?? .zero, startsEditing: startsEditing)
    }

    @ViewBuilder private func popover(_ edit: MarkupEdit) -> some View {
        switch edit.target {
        case .highlight(let highlight):
            if let found = markup.highlights.first(where: { $0.id == highlight }) {
                HighlightPopover(
                    colors: library.highlightColors, color: RGB(found.color), comment: found.comment,
                    onColor: { color in
                        model.setColor(Rgb(color), ofHighlight: highlight, in: id)
                        markup = model.markup(of: id)
                    },
                    onComment: { text in
                        model.setComment(text, ofHighlight: highlight, in: id)
                        markup = model.markup(of: id)
                    },
                    onRemove: {
                        editing = nil
                        model.removeHighlight(highlight, in: id)
                        markup = model.markup(of: id)
                    })
            }
        case .comment(let comment):
            PageCommentPopover(
                text: markup.pageComments.first { $0.id == comment }?.text ?? "", startsEditing: edit.startsEditing,
                onText: { text in
                    model.setText(text, ofComment: comment, in: id)
                    markup = model.markup(of: id)
                },
                onRemove: {
                    editing = nil
                    model.removeComment(comment, in: id)
                    markup = model.markup(of: id)
                })
        }
    }
}

/// The Markup under the open popover, and where it is in the text.
private struct MarkupEdit: Identifiable {
    let target: MarkupTarget
    let rect: CGRect
    var startsEditing = false

    var id: String {
        switch target {
        case .highlight(let id), .comment(let id): id
        }
    }
}

/// The Article Search matches to mark in the text, and which of them is the current one.
struct FoundText: Equatable {
    var ranges: [NSRange] = []
    var current: Int?
    init() {}
    init(ranges: [NSRange], current: Int?) {
        self.ranges = ranges
        self.current = current
    }
}

/// Article Search's bar: the query, "3 of 12", Jumps to the previous and next match, and Done.
private struct FindBar: View {
    @Binding var query: String
    let count: Int
    let current: Int
    /// Jumps by a step: 1 to the next match, -1 to the previous one.
    let jump: (Int) -> Void
    let done: () -> Void
    @FocusState private var isFocused: Bool

    var body: some View {
        HStack(spacing: 12) {
            TextField("Find in Article", text: $query)
                .textFieldStyle(.roundedBorder)
                .focused($isFocused)
                .autocorrectionDisabled()
                .onSubmit { jump(1) }
                .accessibilityIdentifier("article-find-field")
            if !query.isEmpty {
                Text(count == 0 ? "No matches" : "\(current + 1) of \(count)")
                    .font(.caption).monospacedDigit().foregroundStyle(.secondary)
            }
            Button("Previous Match", systemImage: "chevron.up") { jump(-1) }.disabled(count == 0)
            Button("Next Match", systemImage: "chevron.down") { jump(1) }.disabled(count == 0)
            Button("Done", action: done)
        }
        .labelStyle(.iconOnly)
        .padding(.horizontal).padding(.vertical, 8)
        .background(.bar)
        .onAppear { isFocused = true }
    }
}

/// What the text view reports: a selection to Highlight, a spot to Comment on, a tap (at a point
/// of the view), scrolling coming to rest.
struct MarkupActions {
    let highlight: (NSRange) -> Void
    let comment: (Int) -> Void
    let tap: (CGPoint) -> Void
    let rest: () -> Void
}

/// Where the Reader is in its Article: between the text view's points and the Article's UTF-16
/// offsets (Bookmarks ADR-0002), and what of the Article it still has to scroll to. Looking an offset
/// up lays out the text only up to it, never the whole Article. Not observed: scrolling must not
/// redraw the Reader.
@MainActor
final class ArticleLayout {
    /// Space around the Article inside the text view.
    static let margin: CGFloat = 16
    /// The width of the text; a wider view is margin on both sides.
    static let readingWidth: CGFloat = 680

    /// The space left and right of the text in a view `width` wide.
    static func sideInset(forWidth width: CGFloat) -> CGFloat {
        max(margin, (width - readingWidth) / 2)
    }

    weak var manager: NSTextLayoutManager?
    #if canImport(UIKit)
        fileprivate weak var textView: ArticleTextView?
    #else
        weak var scrollView: NSScrollView?
    #endif
    /// The offset to scroll to once the text is laid out; nil when there is none or it was reached.
    private var pending: Int?
    private var saved: Int?
    /// The restored Reading Progress, and how many more times to check that it stays at the top.
    private var settling: (offset: Int, passes: Int)?

    /// Reopens where Reading Progress was left: the line at `offset` ends up at the top, as soon as
    /// the text is in a view that has a size.
    func open(at offset: Int?) {
        pending = offset
        saved = offset
    }

    /// Scrolls to the pending Reading Progress if the view is ready for it. The text keeps being laid
    /// out around it, which moves lines; the next few calls put it back.
    func restoreIfReady() {
        if let offset = pending, hasText, hasSize {
            pending = nil
            scroll(toOffset: offset)
            settling = (offset, 3)
        } else if let (offset, passes) = settling {
            settling = passes > 1 ? (offset, passes - 1) : nil
            if abs(visibleTop - (y(ofOffset: offset) + origin.y)) > 1 { scroll(toOffset: offset) }
        }
    }

    /// The offset at the top of the view if it moved since it was last saved; nil while a restore
    /// is pending, so that reopening never overwrites where the user was.
    func offsetToSave() -> Int? {
        guard let offset = topOffset() else { return nil }
        defer { saved = offset }
        return offset == saved ? nil : offset
    }

    /// The UTF-16 offset of the line at the top of what is visible, below the bars; nil while the
    /// text is not shown or Reading Progress is yet to be restored.
    func topOffset() -> Int? {
        guard pending == nil, hasText else { return nil }
        return offset(atY: visibleTop - origin.y)
    }

    /// Scrolls so that the line holding the UTF-16 `offset` is at the top, `gap` below the bars;
    /// near the end of the Article, so that its last line is at the bottom.
    func scroll(toOffset offset: Int, below gap: CGFloat = 0) {
        let y = y(ofOffset: offset)
        layOut(downTo: y + visibleHeight, from: offset)
        let end = (manager?.usageBoundsForTextContainer.maxY ?? 0) + 2 * origin.y
        // The first line shows with the margin above it.
        let top = y + origin.y - gap
        setVisibleTop(top <= origin.y ? 0 : min(top, end - visibleHeight))
    }

    /// The UTF-16 offset of the character under `point` of the view's content; nil where there is no text.
    func offset(at point: CGPoint) -> Int? {
        guard let manager else { return nil }
        let point = CGPoint(x: point.x - origin.x, y: point.y - origin.y)
        guard let fragment = manager.textLayoutFragment(for: point) else { return nil }
        let frame = fragment.layoutFragmentFrame
        let local = CGPoint(x: point.x - frame.minX, y: point.y - frame.minY)
        guard let line = fragment.textLineFragments.first(where: { $0.typographicBounds.contains(local) })
        else { return nil }
        let start = manager.offset(from: manager.documentRange.location, to: fragment.rangeInElement.location)
        return start + line.characterIndex(for: local)
    }

    /// Where the first line of the UTF-16 `range` is drawn, in the view's content points.
    func rect(of range: NSRange) -> CGRect? {
        guard let manager, let text = textRange(of: range) else { return nil }
        layOut(through: text.endLocation)
        var found: CGRect?
        manager.enumerateTextSegments(in: text, type: .standard, options: []) { _, frame, _, _ in
            found = frame
            return false
        }
        return found?.offsetBy(dx: origin.x, dy: origin.y)
    }

    /// `rect`, a rect of the view's content, as it is placed in the view's visible area, which is
    /// where a popover over it is anchored.
    func visible(_ rect: CGRect) -> CGRect {
        rect.offsetBy(dx: -scrolled.x, dy: -scrolled.y)
    }

    /// Marks the UTF-16 `ranges` (in order) as Article Search matches, the one at `current` stronger,
    /// in place of any marked before. Drawn over the text, not part of it.
    func mark(_ ranges: [NSRange], current: Int?) {
        guard let manager else { return }
        manager.removeRenderingAttribute(.backgroundColor, for: manager.documentRange)
        var at = manager.documentRange.location
        var offset = 0
        for (index, range) in ranges.enumerated() {
            guard let start = manager.location(at, offsetBy: range.location - offset),
                let end = manager.location(start, offsetBy: range.length),
                let text = NSTextRange(location: start, end: end)
            else { continue }
            let color = PlatformColor.systemYellow.withAlphaComponent(index == current ? 0.9 : 0.4)
            manager.addRenderingAttribute(.backgroundColor, value: color, for: text)
            (at, offset) = (end, range.upperBound)
        }
    }

    /// Where in the text container the line holding the UTF-16 `offset` starts.
    private func y(ofOffset offset: Int) -> CGFloat {
        guard let manager, let location = manager.location(manager.documentRange.location, offsetBy: offset)
        else { return 0 }
        layOut(through: location)
        guard let fragment = manager.textLayoutFragment(for: location) else { return 0 }
        let local = manager.offset(from: fragment.rangeInElement.location, to: location)
        let line = fragment.textLineFragments.last { $0.characterRange.location <= local }
        return fragment.layoutFragmentFrame.minY + (line?.typographicBounds.minY ?? 0)
    }

    /// The UTF-16 offset of the line at `y` in the text container, the last line for a `y` below it.
    private func offset(atY y: CGFloat) -> Int {
        guard let manager else { return 0 }
        let start = manager.documentRange.location
        guard let fragment = manager.textLayoutFragment(for: CGPoint(x: 0, y: max(0, y))) else {
            return y > 0 ? manager.offset(from: start, to: manager.documentRange.endLocation) : 0
        }
        let local = y - fragment.layoutFragmentFrame.minY
        let line = fragment.textLineFragments.last { $0.typographicBounds.minY <= local }
        return manager.offset(from: start, to: fragment.rangeInElement.location) + (line?.characterRange.location ?? 0)
    }

    private func textRange(of range: NSRange) -> NSTextRange? {
        guard let manager, let start = manager.location(manager.documentRange.location, offsetBy: range.location),
            let end = manager.location(start, offsetBy: range.length)
        else { return nil }
        return NSTextRange(location: start, end: end)
    }

    /// Lays out the text from its start through `location`: positions below it stay unknown.
    private func layOut(through location: NSTextLocation) {
        guard let manager, let upTo = NSTextRange(location: manager.documentRange.location, end: location)
        else { return }
        manager.ensureLayout(for: upTo)
    }

    private var hasText: Bool {
        ((manager?.textContentManager as? NSTextContentStorage)?.textStorage?.length ?? 0) > 0
    }

    /// Lays out the text from the UTF-16 `offset` on until a line ends at `y` in the text container, or the text does.
    private func layOut(downTo y: CGFloat, from offset: Int) {
        guard let manager, let start = manager.location(manager.documentRange.location, offsetBy: offset) else {
            return
        }
        manager.enumerateTextLayoutFragments(from: start, options: .ensuresLayout) { $0.layoutFragmentFrame.maxY < y }
    }

    #if canImport(UIKit)
        private var hasSize: Bool { (textView?.bounds.width ?? 0) > 0 }
        /// The content's point where the text container starts.
        private var origin: CGPoint {
            guard let textView else { return .zero }
            return CGPoint(x: textView.textContainerInset.left, y: textView.textContainerInset.top)
        }
        private var scrolled: CGPoint { textView?.contentOffset ?? .zero }
        /// The content's point at the top of what is visible, below the bars.
        private var visibleTop: CGFloat {
            guard let textView else { return 0 }
            return textView.contentOffset.y + textView.contentInset.top
        }
        private var visibleHeight: CGFloat {
            guard let textView else { return 0 }
            return textView.bounds.height - textView.contentInset.top - textView.contentInset.bottom
        }
        private func setVisibleTop(_ y: CGFloat) {
            textView?.scroll(toVisibleTop: y)
        }
    #else
        private var textView: NSTextView? { scrollView?.documentView as? NSTextView }
        private var hasSize: Bool { (scrollView?.contentView.bounds.width ?? 0) > 0 }
        private var origin: CGPoint { textView?.textContainerOrigin ?? .zero }
        private var scrolled: CGPoint { scrollView?.contentView.bounds.origin ?? .zero }
        private var visibleTop: CGFloat {
            guard let scrollView else { return 0 }
            return scrollView.contentView.bounds.origin.y + scrollView.contentInsets.top
        }
        private var visibleHeight: CGFloat {
            guard let scrollView else { return 0 }
            return scrollView.contentView.bounds.height - scrollView.contentInsets.top - scrollView.contentInsets.bottom
        }
        private func setVisibleTop(_ y: CGFloat) {
            guard let scrollView else { return }
            scrollView.contentView.scroll(to: CGPoint(x: 0, y: y - scrollView.contentInsets.top))
            scrollView.reflectScrolledClipView(scrollView.contentView)
        }
    #endif
}

/// Markdown drawn as the Reader shows it: a TextKit 2 text view that scrolls itself, so only the
/// text near the screen is laid out, and can be selected from but not edited. Images are drawn from
/// the kept files, so offline too. Highlights are background colors over the styled text, a
/// Comment's spot is dotted underneath. The text is laid out `ArticleLayout.readingWidth` wide at
/// most, centered, with `ArticleLayout.margin` around it.
@MainActor struct ArticleText {
    /// The Article; the text is set when this changes.
    let id: String
    let markdown: String
    let layout: ArticleLayout
    let images: ImageSource
    let markup: ArticleMarkup
    let found: FoundText
    let actions: MarkupActions

    /// What the text view's delegate and the drawn images need to outlive an update.
    @MainActor final class Coordinator: NSObject {
        let display = MarkerDisplay()
        let attachments: ImageAttachments
        var actions: MarkupActions
        /// The Article that is set as the text.
        var shown: String?
        /// The Markup that is drawn.
        var painted: ArticleMarkup?
        /// The Article Search matches that are marked.
        var marked = FoundText()
        init(_ images: ImageSource, _ actions: MarkupActions) {
            attachments = ImageAttachments(images)
            self.actions = actions
        }
    }

    func makeCoordinator() -> Coordinator { Coordinator(images, actions) }

    /// Sets the text if the Article is another one, styles it and draws the Markup over it unless
    /// both are as they were. Returns whether the text was set.
    func update(_ storage: NSTextStorage, setText: (String) -> Void, _ coordinator: Coordinator) -> Bool {
        coordinator.actions = actions
        let textChanged = coordinator.shown != id
        if textChanged {
            setText(markdown)
            coordinator.shown = id
        }
        if textChanged || coordinator.painted != markup {
            MarkdownStyler.style(storage, caret: nil, images: coordinator.attachments)
            paint(storage)
            coordinator.painted = markup
            coordinator.marked = FoundText(ranges: [], current: nil)  // styling may have dropped the marks
        }
        if coordinator.marked != found {
            layout.mark(found.ranges, current: found.current)
            coordinator.marked = found
        }
        return textChanged
    }

    private func paint(_ storage: NSTextStorage) {
        storage.beginEditing()
        defer { storage.endEditing() }
        for highlight in markup.highlights {
            let range = NSRange(location: Int(highlight.start), length: Int(highlight.end - highlight.start))
            guard NSMaxRange(range) <= storage.length else { continue }
            storage.addAttribute(
                .backgroundColor, value: PlatformColor(highlight.color).withAlphaComponent(0.5), range: range)
        }
        for comment in markup.pageComments {
            guard let range = markup.range(of: .comment(comment.id), length: storage.length) else { continue }
            storage.addAttributes(
                [
                    .underlineStyle: NSUnderlineStyle.patternDot.union(.single).rawValue,
                    .underlineColor: PlatformColor.label,
                ],
                range: range)
        }
    }
}

extension PlatformColor {
    fileprivate convenience init(_ color: Rgb) {
        self.init(
            red: CGFloat(color.r) / 255, green: CGFloat(color.g) / 255, blue: CGFloat(color.b) / 255, alpha: 1)
    }
}

#if canImport(UIKit)
    /// A text view that keeps the text in the reading width and restores Reading Progress once it has a size.
    private final class ArticleTextView: UITextView {
        weak var articleLayout: ArticleLayout?

        /// Until it is scrolled, the Article stays at its top, below the bars, as they come and go
        /// and as the text is set.
        private var hasScrolled = false

        /// Scrolls so that the content's `y` is at the top of what is visible, below the bars.
        func scroll(toVisibleTop y: CGFloat) {
            hasScrolled = true
            setContentOffset(CGPoint(x: contentOffset.x, y: y - contentInset.top), animated: false)
        }

        override func layoutSubviews() {
            let safe = safeAreaInsets
            let side = ArticleLayout.sideInset(forWidth: bounds.width - safe.left - safe.right)
            let insets = UIEdgeInsets(
                top: ArticleLayout.margin, left: safe.left + side, bottom: ArticleLayout.margin,
                right: safe.right + side)
            if textContainerInset != insets { textContainerInset = insets }
            let bars = UIEdgeInsets(top: safe.top, left: 0, bottom: safe.bottom, right: 0)
            if contentInset != bars { contentInset = bars }
            if isDragging || isDecelerating { hasScrolled = true }
            super.layoutSubviews()
            if !hasScrolled && contentOffset.y != -bars.top { contentOffset.y = -bars.top }
            articleLayout?.restoreIfReady()
        }
    }

    extension ArticleText: UIViewRepresentable {
        func makeUIView(context: Context) -> UITextView {
            let view = ArticleTextView(usingTextLayoutManager: true)
            (view.textLayoutManager?.textContentManager as? NSTextContentStorage)?.delegate =
                context.coordinator.display
            view.delegate = context.coordinator
            view.isEditable = false
            view.backgroundColor = .clear
            view.contentInsetAdjustmentBehavior = .never
            view.textContainer.lineFragmentPadding = 0
            let tap = UITapGestureRecognizer(target: context.coordinator, action: #selector(Coordinator.tapped))
            tap.cancelsTouchesInView = false
            tap.delegate = context.coordinator
            view.addGestureRecognizer(tap)
            view.articleLayout = layout
            layout.manager = view.textLayoutManager
            layout.textView = view
            return view
        }

        /// All the room there is: a scrolling text view has no size of its own.
        func sizeThatFits(_ proposal: ProposedViewSize, uiView: UITextView, context: Context) -> CGSize? {
            proposal.replacingUnspecifiedDimensions()
        }

        func updateUIView(_ view: UITextView, context: Context) {
            if update(view.textStorage, setText: { view.text = $0 }, context.coordinator) {
                view.setNeedsLayout()  // Reading Progress is restored once laid out
            }
        }
    }

    extension ArticleText.Coordinator: UITextViewDelegate, UIGestureRecognizerDelegate {
        /// A selection offers Highlight and Comment before the system's own actions.
        func textView(
            _ textView: UITextView, editMenuForTextIn range: NSRange, suggestedActions: [UIMenuElement]
        ) -> UIMenu? {
            guard range.length > 0 else { return nil }
            let highlight = UIAction(title: String(localized: "Highlight"), image: UIImage(systemName: "highlighter")) {
                [weak self, weak textView] _ in
                textView?.selectedRange = NSRange(location: range.location, length: 0)
                self?.actions.highlight(range)
            }
            let comment = UIAction(title: String(localized: "Comment"), image: UIImage(systemName: "text.bubble")) {
                [weak self, weak textView] _ in
                textView?.selectedRange = NSRange(location: range.location, length: 0)
                self?.actions.comment(range.location)
            }
            return UIMenu(children: [highlight, comment] + suggestedActions)
        }

        func scrollViewDidEndDecelerating(_ scrollView: UIScrollView) { actions.rest() }

        func scrollViewDidEndDragging(_ scrollView: UIScrollView, willDecelerate decelerate: Bool) {
            if !decelerate { actions.rest() }
        }

        @objc func tapped(_ tap: UITapGestureRecognizer) {
            actions.tap(tap.location(in: tap.view))
        }

        func gestureRecognizer(_ a: UIGestureRecognizer, shouldRecognizeSimultaneouslyWith b: UIGestureRecognizer)
            -> Bool
        { true }
    }
#else
    /// A scroll view that keeps the text in the reading width and restores Reading Progress once it has a size.
    private final class ArticleScrollView: NSScrollView {
        weak var articleLayout: ArticleLayout?

        override func layout() {
            let side = ArticleLayout.sideInset(forWidth: bounds.width)
            let inset = NSSize(width: side, height: ArticleLayout.margin)
            if let text = documentView as? NSTextView, text.textContainerInset != inset {
                text.textContainerInset = inset
            }
            super.layout()
            articleLayout?.restoreIfReady()
        }
    }

    extension ArticleText: NSViewRepresentable {
        func makeNSView(context: Context) -> NSScrollView {
            let view = NSTextView(usingTextLayoutManager: true)
            (view.textLayoutManager?.textContentManager as? NSTextContentStorage)?.delegate =
                context.coordinator.display
            view.delegate = context.coordinator
            view.isEditable = false
            view.drawsBackground = false
            view.isVerticallyResizable = true
            view.autoresizingMask = .width
            view.maxSize = NSSize(width: CGFloat.greatestFiniteMagnitude, height: CGFloat.greatestFiniteMagnitude)
            view.textContainer?.lineFragmentPadding = 0
            view.textContainer?.widthTracksTextView = true
            view.addGestureRecognizer(
                NSClickGestureRecognizer(target: context.coordinator, action: #selector(Coordinator.clicked)))
            let scroll = ArticleScrollView()
            scroll.documentView = view
            scroll.hasVerticalScroller = true
            scroll.drawsBackground = false
            scroll.articleLayout = layout
            NotificationCenter.default.addObserver(
                context.coordinator, selector: #selector(Coordinator.scrollEnded),
                name: NSScrollView.didEndLiveScrollNotification, object: scroll)
            layout.manager = view.textLayoutManager
            layout.scrollView = scroll
            return scroll
        }

        func sizeThatFits(_ proposal: ProposedViewSize, nsView: NSScrollView, context: Context) -> CGSize? {
            proposal.replacingUnspecifiedDimensions()
        }

        func updateNSView(_ scroll: NSScrollView, context: Context) {
            guard let view = scroll.documentView as? NSTextView, let storage = view.textStorage else { return }
            if update(storage, setText: { view.string = $0 }, context.coordinator) {
                scroll.needsLayout = true  // Reading Progress is restored once laid out
            }
        }
    }

    extension ArticleText.Coordinator: NSTextViewDelegate {
        /// A selection offers Highlight and Comment in the context menu.
        func textView(_ view: NSTextView, menu: NSMenu, for event: NSEvent, at charIndex: Int) -> NSMenu? {
            guard view.selectedRange().length > 0 else { return menu }
            let highlight = NSMenuItem(
                title: String(localized: "Highlight"), action: #selector(highlightSelection), keyEquivalent: "")
            let comment = NSMenuItem(
                title: String(localized: "Comment"), action: #selector(commentOnSelection), keyEquivalent: "")
            for item in [highlight, comment] {
                item.target = self
                item.representedObject = view
            }
            menu.insertItem(comment, at: 0)
            menu.insertItem(highlight, at: 0)
            menu.insertItem(.separator(), at: 2)
            return menu
        }

        @objc private func highlightSelection(_ item: NSMenuItem) {
            guard let view = item.representedObject as? NSTextView else { return }
            let range = view.selectedRange()
            view.setSelectedRange(NSRange(location: range.location, length: 0))
            actions.highlight(range)
        }

        @objc private func commentOnSelection(_ item: NSMenuItem) {
            guard let view = item.representedObject as? NSTextView else { return }
            let range = view.selectedRange()
            view.setSelectedRange(NSRange(location: range.location, length: 0))
            actions.comment(range.location)
        }

        @objc func scrollEnded(_ note: Notification) { actions.rest() }

        @objc func clicked(_ click: NSClickGestureRecognizer) {
            actions.tap(click.location(in: click.view))
        }
    }
#endif
