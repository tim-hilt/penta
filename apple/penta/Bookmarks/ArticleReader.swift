import SwiftUI

/// The Reader: a Bookmark's Article Text (each link reduced to its text), read-only, in the Markdown
/// styling of ADR-0028 with every marker hidden, in the app's Appearance. Open Page opens the page through `WebLinks`. It
/// reopens where the user left off (Reading Progress, saved whenever the Reader rests) and has
/// Immersive Mode: a tap hides everything but the Article, on macOS full screen does. Selecting text
/// offers Highlight, in the Default Highlight Color, and Comment, on the spot; a tap on either opens
/// the Books' popover to recolor, comment on or remove it. Find (the magnifier, ⌘F, ⌘G) is
/// Article Search: the text view's own find bar, which finds, counts, marks and scrolls to matches.
/// The text view scrolls itself, so only the text on screen and near it is laid out and drawn.
struct ArticleReader: View {
    @Environment(BookmarksWindow.self) private var window
    @Environment(BookmarksModel.self) private var model
    @Environment(LibraryModel.self) private var library
    @Environment(\.openURL) private var openURL
    @Environment(\.scenePhase) private var scenePhase
    let id: String

    @State private var layout: ArticleLayout
    @State private var scrubber: Scrubber
    @State private var isImmersive = false
    @State private var text: ArticleText?
    @State private var markup = ArticleMarkup(highlights: [], pageComments: [])
    @State private var editing: MarkupEdit?

    init(id: String) {
        self.id = id
        let layout = ArticleLayout()
        _layout = State(initialValue: layout)
        _scrubber = State(initialValue: Scrubber(of: { [weak layout] in layout }))
    }

    private var bookmark: Bookmark? { model.bookmarks.first { $0.id == id } }

    var body: some View {
        // Not a `Group`: without content yet, that never appears on a Mac, and appearing is what reads the text.
        ZStack {
            if let text {
                // The text scrolls under the bars, so the view fills the screen.
                ArticleBody(
                    id: id, text: text, layout: layout,
                    images: AttachmentSource(add: { _ in nil }, read: { model.image($0, of: id) }),
                    markup: markup, pageCommentColor: library.highlightColors[0].tint,
                    actions: MarkupActions(
                        highlight: highlight, comment: comment, tap: tapped, rest: saveProgress,
                        open: { openURL($0) }, scroll: { scrubber.viewportMoved() })
                )
                // Inside `ignoresSafeArea`, so the anchor shares the text view's frame,
                // whose coordinates `editing.rect` is in.
                .popover(item: $editing, attachmentAnchor: .rect(.rect(editing?.rect ?? .zero))) { edit in
                    popover(edit)
                }
                .ignoresSafeArea(.container, edges: .vertical)
                .overlay { ScrubberView(scrubber: scrubber) }
            }
        }
        .onAppear {
            text = bookmark.flatMap(model.articleText(of:))
            reloadMarkup()
            // Reading Progress is stored as an Article offset.
            layout.open(
                at: bookmark?.progress.flatMap { p in text.map { Int($0.textOffset(articleOffset: p.offset)) } })
            if let launched = window.launchFind {
                window.launchFind = nil
                layout.presentFind(prefilling: launched)
            }
        }
        .onDisappear { saveProgress() }
        .onChange(of: scenePhase) { if scenePhase == .background { saveProgress() } }
        .navigationTitle(bookmark?.title ?? "")
        .toolbar {
            if let url = bookmark.flatMap({ URL(string: $0.address) }) {
                Button("Open Page", systemImage: "safari") { openURL(url) }
            }
            Button("Find in Article", systemImage: "magnifyingglass") { layout.presentFind() }
                #if os(iOS)
                    .keyboardShortcut("f")
                #endif
                .accessibilityIdentifier("article-find")
            Button("Details", systemImage: "info.circle") { window.detailsID = id }
                .accessibilityIdentifier("bookmark-details")
        }
        #if os(iOS)
            .navigationBarTitleDisplayMode(.inline)
            .toolbarVisibility(isImmersive ? .hidden : .automatic, for: .navigationBar)
            .statusBarHidden(isImmersive)
            .background(SwipeBack())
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
            .focusedSceneValue(\.articleLayout, layout)
        #endif
        .bookmarkDetailsSheet(isInFront: true)
        .accessibilityIdentifier("article-reader")
    }

    private func saveProgress() {
        guard let text, let offset = layout.offsetToSave() else { return }
        model.saveProgress(id: id, offset: offset, of: text)
    }

    /// Reads the Markup again, in offsets of the text the Reader shows.
    private func reloadMarkup() {
        if let text { markup = model.markup(of: id, in: text) }
    }

    private func highlight(_ range: NSRange) {
        guard let text,
            model.highlight(range, of: text, in: id, color: ArticleColor(library.defaultHighlightColor.tint)) != nil
        else { return }
        reloadMarkup()
    }

    /// Puts a Comment on the spot, and opens it for typing.
    private func comment(at offset: Int) {
        guard let text, let added = model.commentSpot(at: offset, of: text, in: id) else { return }
        reloadMarkup()
        let length = layout.length
        let character = NSRange(location: max(0, min(offset, length - 1)), length: 1)
        open(.comment(added.id), at: layout.rect(of: character), startsEditing: true)
    }

    /// A tap at `point` in the text: on Markup it opens it, elsewhere it is Immersive Mode's.
    private func tapped(at point: CGPoint) {
        let length = layout.length
        if let note = layout.note(at: point) {
            open(note.target, at: CGRect(origin: point, size: CGSize(width: 1, height: 1)))
            return
        }
        let offset = layout.offset(at: point)
        if let offset, let target = markup.target(at: offset, length: length),
            let range = markup.range(of: target, length: length)
        {
            // At the tapped line: a Highlight may go on for more than a screen.
            open(target, at: layout.rect(of: range, onLineOf: offset))
        } else {
            #if os(macOS)
                // Clicks on the text are for selecting it; those beside it are Immersive Mode's.
                guard offset == nil else { return }
            #endif
            isImmersive.toggle()
        }
    }

    /// Opens the popover of `target` over `rect` of the text view's content.
    private func open(_ target: MarkupTarget, at rect: CGRect?, startsEditing: Bool = false) {
        editing = MarkupEdit(target: target, rect: rect.map(layout.visible) ?? .zero, startsEditing: startsEditing)
    }

    @ViewBuilder private func popover(_ edit: MarkupEdit) -> some View {
        switch edit.target {
        case .highlight(let highlight):
            if let found = markup.highlights.first(where: { $0.id == highlight }) {
                HighlightPopover(
                    colors: library.highlightColors, color: RGB(found.color), comment: found.comment,
                    onColor: { color in
                        model.setColor(ArticleColor(color), ofHighlight: highlight, in: id)
                        reloadMarkup()
                    },
                    onComment: { text in
                        model.setComment(text, ofHighlight: highlight, in: id)
                        reloadMarkup()
                    },
                    onRemove: {
                        editing = nil
                        model.removeHighlight(highlight, in: id)
                        reloadMarkup()
                    })
            }
        case .comment(let comment):
            PageCommentPopover(
                text: markup.pageComments.first { $0.id == comment }?.text ?? "", startsEditing: edit.startsEditing,
                onText: { text in
                    model.setText(text, ofComment: comment, in: id)
                    reloadMarkup()
                },
                onRemove: {
                    editing = nil
                    model.removeComment(comment, in: id)
                    reloadMarkup()
                })
        }
    }
}

#if os(iOS)
    /// Keeps the edge swipe back working while the navigation bar is hidden, which UIKit otherwise turns off.
    private struct SwipeBack: UIViewControllerRepresentable {
        func makeUIViewController(context: Context) -> Controller { Controller() }
        func updateUIViewController(_ controller: Controller, context: Context) {}

        final class Controller: UIViewController, UIGestureRecognizerDelegate {
            private weak var navigation: UINavigationController?
            private weak var previous: UIGestureRecognizerDelegate?

            override func viewDidAppear(_ animated: Bool) {
                super.viewDidAppear(animated)
                guard let pop = navigationController?.interactivePopGestureRecognizer else { return }
                navigation = navigationController
                previous = pop.delegate
                pop.delegate = self
            }

            override func viewWillDisappear(_ animated: Bool) {
                super.viewWillDisappear(animated)
                navigation?.interactivePopGestureRecognizer?.delegate = previous
            }

            func gestureRecognizerShouldBegin(_ gesture: UIGestureRecognizer) -> Bool {
                (navigation?.viewControllers.count ?? 0) > 1
            }
        }
    }
#endif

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

/// What the text view reports: a selection to Highlight, a spot to Comment on, a tap (at a point
/// of the view), scrolling coming to rest, a link to open (the text view never opens one itself),
/// the text scrolling.
struct MarkupActions {
    let highlight: (NSRange) -> Void
    let comment: (Int) -> Void
    let tap: (CGPoint) -> Void
    let rest: () -> Void
    let open: (URL) -> Void
    var scroll: () -> Void = {}
}

/// Where the Reader is in its Article: between the text view's points and the UTF-16 offsets of
/// the Article Text it shows, and what of it the Reader still has to scroll to. Looking an offset
/// up lays out the text only up to it, never the whole Article. Not observed: scrolling must not
/// redraw the Reader.
@MainActor
final class ArticleLayout: Scrubbable {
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

    /// Called after each layout of the view: shows a pending find bar and scrolls to the pending
    /// Reading Progress once the view is ready for them. The text keeps being laid out around the
    /// Reading Progress, which moves lines; the next few calls put it back.
    func didLayOut() {
        showPendingFind()
        if let width = textView?.bounds.width, width != notesWidth { placeNotes() }
        if let offset = pending, hasText, hasSize {
            pending = nil
            scroll(toOffset: offset)
            settling = (offset, 3)
        } else if let (offset, passes) = settling {
            settling = passes > 1 ? (offset, passes - 1) : nil
            if abs(visibleTop - (y(ofOffset: offset) + origin.y)) > 1 { scroll(toOffset: offset) }
        }
    }

    // MARK: Scrub

    /// The share of the text above the top of the screen, counted in UTF-16 units, not points: the
    /// text's height is known only as far as it is laid out. 1 once the end shows.
    var scrubFraction: Double? {
        guard hasSize, let top = topOffset() else { return nil }
        return showsEnd ? 1 : Double(top) / Double(length)
    }

    var scrubLabel: PlaceName? {
        guard let fraction = scrubFraction else { return nil }
        let percent = fraction.formatted(.percent.precision(.fractionLength(0)))
        return PlaceName(name: percent, spokenName: percent)
    }

    // The Article has no Jump history.
    func beginScrub() {}
    func endScrub() {}

    func scrub(to fraction: Double) {
        guard hasText else { return }
        scroll(toOffset: min(Int(min(max(fraction, 0), 1) * Double(length)), length - 1))
    }

    /// Whether the last line is on screen: the line at the bottom of the text, above its margin, is the last.
    private var showsEnd: Bool {
        guard let manager else { return false }
        let bottom = CGPoint(x: 0, y: visibleTop + visibleHeight - 2 * origin.y - 1)
        guard let fragment = manager.textLayoutFragment(for: bottom) else { return false }
        return fragment.rangeInElement.endLocation.compare(manager.documentRange.endLocation) != .orderedAscending
    }

    private let icons = NoteIcons()
    private var notes: [MarkupNote] = []
    /// The width of the view the Comment icons were placed for.
    private var notesWidth: CGFloat = 0

    /// Shows an icon beside the text for each of `notes`.
    func show(notes: [MarkupNote]) {
        guard notes != self.notes else { return }
        self.notes = notes
        placeNotes()
    }

    private func placeNotes() {
        guard let textView, hasSize else { return }
        notesWidth = textView.bounds.width
        icons.show(notes, in: textView, textEnd: textEnd) { rect(of: NSRange(location: $0, length: 1)) }
    }

    /// The Comment whose icon is at `point` of the view's content.
    func note(at point: CGPoint) -> MarkupNote? { icons.note(at: point) }

    /// Shows the system find bar over the text, with `query` filled in if given. Waits until the text
    /// is in a window if it isn't yet.
    func presentFind(prefilling query: String? = nil) {
        pendingFind = FindRequest(query: query)
        showPendingFind()
    }

    private struct FindRequest { let query: String? }
    private var pendingFind: FindRequest?

    private func showPendingFind() {
        guard let request = pendingFind, hasText, hasSize, hasWindow else { return }
        pendingFind = nil
        // Not while the view is laying out.
        Task { @MainActor in self.showFindBar(prefilling: request.query) }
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

    /// Where the first line of the UTF-16 `range` is drawn, or the one holding its character at
    /// `offset`, in the view's content points.
    func rect(of range: NSRange, onLineOf offset: Int? = nil) -> CGRect? {
        let character = offset.flatMap { rect(of: NSRange(location: $0, length: 1)) }
        guard let manager, let text = textRange(of: range) else { return nil }
        layOut(through: text.endLocation)
        var found: CGRect?
        manager.enumerateTextSegments(in: text, type: .standard, options: []) { _, frame, _, _ in
            let frame = frame.offsetBy(dx: origin.x, dy: origin.y)
            if let character, !(frame.minY..<frame.maxY).contains(character.midY) { return true }
            found = frame
            return false
        }
        return found
    }

    /// `rect`, a rect of the view's content, as it is placed in the view's visible area, which is
    /// where a popover over it is anchored.
    func visible(_ rect: CGRect) -> CGRect {
        rect.offsetBy(dx: -scrolled.x, dy: -scrolled.y)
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

    /// Lays out the text from its start through the character at `location`: positions below it stay unknown.
    private func layOut(through location: NSTextLocation) {
        // Through, not up to: a range ending where a line starts may leave that line out, as it does the
        // empty last one.
        guard let manager,
            let upTo = NSTextRange(
                location: manager.documentRange.location, end: manager.location(location, offsetBy: 1) ?? location)
        else { return }
        manager.ensureLayout(for: upTo)
    }

    /// The length of the text, in UTF-16 units.
    var length: Int {
        (manager?.textContentManager as? NSTextContentStorage)?.textStorage?.length ?? 0
    }

    private var hasText: Bool { length > 0 }

    /// Lays out the text from the UTF-16 `offset` on until a line ends at `y` in the text container, or the text does.
    private func layOut(downTo y: CGFloat, from offset: Int) {
        guard let manager, let start = manager.location(manager.documentRange.location, offsetBy: offset) else {
            return
        }
        manager.enumerateTextLayoutFragments(from: start, options: .ensuresLayout) { $0.layoutFragmentFrame.maxY < y }
    }

    #if canImport(UIKit)
        private var hasSize: Bool { (textView?.bounds.width ?? 0) > 0 }
        private var hasWindow: Bool { textView?.window != nil }
        private func showFindBar(prefilling query: String?) {
            guard let interaction = textView?.findInteraction else { return }
            if let query { interaction.searchText = query }
            interaction.presentFindNavigator(showingReplace: false)
        }
        /// The content's point where the text container starts.
        private var origin: CGPoint {
            guard let textView else { return .zero }
            return CGPoint(x: textView.textContainerInset.left, y: textView.textContainerInset.top)
        }
        private var scrolled: CGPoint { textView?.contentOffset ?? .zero }
        /// The content's x where the text container ends.
        private var textEnd: CGFloat { (textView?.bounds.width ?? 0) - (textView?.textContainerInset.right ?? 0) }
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
        private var hasWindow: Bool { textView?.window != nil }
        private func showFindBar(prefilling query: String?) {
            if let query {
                NSPasteboard(name: .find).clearContents()
                NSPasteboard(name: .find).setString(query, forType: .string)
            }
            find(.showFindInterface)
            if query != nil { findNext() }
        }
        /// Edit > Find > Find Next (⌘G) and Find Previous (⇧⌘G), going around at either end.
        func findNext() { find(.nextMatch) }
        func findPrevious() { find(.previousMatch) }
        private func find(_ action: NSTextFinder.Action) {
            let item = NSMenuItem()
            item.tag = action.rawValue
            textView?.performFindPanelAction(item)
        }
        private var origin: CGPoint { textView?.textContainerOrigin ?? .zero }
        private var scrolled: CGPoint { scrollView?.contentView.bounds.origin ?? .zero }
        private var textEnd: CGFloat { (textView?.bounds.width ?? 0) - origin.x }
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

/// The Article Text drawn as the Reader shows it: a TextKit 2 text view that scrolls itself, so only the
/// text near the screen is laid out, and can be selected from but not edited. Images are drawn from
/// the kept files, so offline too. Highlights are background colors over the styled text, a
/// Comment's spot is dotted underneath, both drawn as rendering attributes. The text is laid out
/// `ArticleLayout.readingWidth` wide at most, centered, with `ArticleLayout.margin` around it. Links
/// get their link attribute from the Article Text's ranges, as the text holds no link syntax.
@MainActor struct ArticleBody {
    /// The Article; the text is set when this changes.
    let id: String
    let text: ArticleText
    let layout: ArticleLayout
    let images: AttachmentSource
    let markup: ArticleMarkup
    /// The color of the icon of a Comment on a spot, as the Books draw it.
    var pageCommentColor = RGB(1, 0.92, 0.24)
    let actions: MarkupActions

    /// What the text view's delegate and the drawn images need to outlive an update.
    @MainActor final class Coordinator: NSObject {
        let display = MarkerDisplay()
        let pictures: ImageAttachments
        var actions: MarkupActions
        /// The Article that is set as the text.
        var shown: String?
        /// The Markup that is drawn.
        var painted: ArticleMarkup?
        init(_ images: AttachmentSource, _ actions: MarkupActions) {
            pictures = ImageAttachments(images)
            self.actions = actions
        }
    }

    func makeCoordinator() -> Coordinator { Coordinator(images, actions) }

    /// Sets the text if the Article is another one and styles it; draws the Markup over it when it
    /// changed. Markup is drawn as rendering attributes of `manager`, which sit over the text's own
    /// attributes, so changing it never restyles the text and clearing it gives back what was under
    /// it. Returns whether the text was set.
    func update(
        _ storage: NSTextStorage, _ manager: NSTextLayoutManager?, setText: (String) -> Void,
        _ coordinator: Coordinator
    ) -> Bool {
        coordinator.actions = actions
        let textChanged = coordinator.shown != id
        if textChanged {
            setText(text.text())
            coordinator.shown = id
            MarkdownStyler.style(storage, caret: nil, images: coordinator.pictures)
            link(storage)
            coordinator.painted = nil  // new text has no Markup drawn
        }
        if coordinator.painted != markup, let manager {
            paint(in: manager, length: storage.length)
            coordinator.painted = markup
        }
        return textChanged
    }

    private func link(_ storage: NSTextStorage) {
        for link in text.links() {
            guard let url = URL(string: link.address) else { continue }
            MarkdownStyler.linked(
                storage, url, range: NSRange(location: Int(link.start), length: Int(link.end - link.start)))
        }
    }

    /// The rendering attributes Markup is drawn with.
    private static let markupKeys: [NSAttributedString.Key] = [.backgroundColor, .underlineStyle, .underlineColor]

    /// Draws `markup` as rendering attributes of `manager` over a text `length` UTF-16 units long, in
    /// place of the Markup drawn before.
    private func paint(in manager: NSTextLayoutManager, length: Int) {
        let whole = manager.documentRange
        for key in Self.markupKeys { manager.removeRenderingAttribute(key, for: whole) }
        func apply(_ attributes: [NSAttributedString.Key: Any], to range: NSRange) {
            guard NSMaxRange(range) <= length, range.length > 0,
                let start = manager.location(whole.location, offsetBy: range.location),
                let end = manager.location(start, offsetBy: range.length),
                let span = NSTextRange(location: start, end: end)
            else { return }
            for (key, value) in attributes { manager.addRenderingAttribute(key, value: value, for: span) }
        }
        for highlight in markup.highlights {
            apply(
                [.backgroundColor: PlatformColor(highlight.color).withAlphaComponent(0.5)],
                to: NSRange(location: Int(highlight.start), length: Int(highlight.end - highlight.start)))
        }
        for comment in markup.pageComments {
            guard let range = markup.range(of: .comment(comment.id), length: length) else { continue }
            apply(
                [
                    .underlineStyle: NSUnderlineStyle.patternDot.union(.single).rawValue,
                    .underlineColor: PlatformColor.label,
                ], to: range)
        }
        // UIKit draws rendering attributes only as it lays text out: the text on screen is laid out again, the
        // rest is when it scrolls in. Not all of it, which would lay out again all that is above the screen.
        manager.invalidateLayout(for: manager.textViewportLayoutController.viewportRange ?? whole)
    }
}

extension PlatformColor {
    fileprivate convenience init(_ color: ArticleColor) {
        self.init(
            red: CGFloat(color.r) / 255, green: CGFloat(color.g) / 255, blue: CGFloat(color.b) / 255, alpha: 1)
    }
}

#if canImport(UIKit)
    /// A text view that keeps the text in the reading width and restores Reading Progress once it has a size.
    private final class ArticleTextView: UITextView {
        weak var articleLayout: ArticleLayout?

        /// Until it is scrolled, the Article stays at its top, below the bars, as they come and go
        /// and as the text is set. The find bar scrolls it too, to its matches.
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
            if isDragging || isDecelerating || findInteraction?.isFindNavigatorVisible == true { hasScrolled = true }
            super.layoutSubviews()
            if !hasScrolled && contentOffset.y != -bars.top { contentOffset.y = -bars.top }
            articleLayout?.didLayOut()
        }
    }

    extension ArticleBody: UIViewRepresentable {
        func makeUIView(context: Context) -> UITextView {
            let view = ArticleTextView(usingTextLayoutManager: true)
            (view.textLayoutManager?.textContentManager as? NSTextContentStorage)?.delegate =
                context.coordinator.display
            view.delegate = context.coordinator
            view.isEditable = false
            view.linkTextAttributes = MarkdownStyler.linkAppearance
            view.isFindInteractionEnabled = true
            view.backgroundColor = .clear
            // The Scrubber stands in for it.
            view.showsVerticalScrollIndicator = false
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
            if update(view.textStorage, view.textLayoutManager, setText: { view.text = $0 }, context.coordinator) {
                view.setNeedsLayout()  // Reading Progress is restored once laid out
            }
            layout.show(notes: markup.notes(pageCommentColor: pageCommentColor))
        }
    }

    extension ArticleBody.Coordinator: UITextViewDelegate, UIGestureRecognizerDelegate {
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

        /// A link opens through the app, not the system's browser.
        func textView(_ textView: UITextView, primaryActionFor textItem: UITextItem, defaultAction: UIAction)
            -> UIAction?
        {
            guard case .link(let url) = textItem.content else { return defaultAction }
            return UIAction { [weak self] _ in self?.actions.open(url) }
        }

        func scrollViewDidScroll(_ scrollView: UIScrollView) { actions.scroll() }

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
            articleLayout?.didLayOut()
        }
    }

    extension ArticleBody: NSViewRepresentable {
        func makeNSView(context: Context) -> NSScrollView {
            let view = NSTextView(usingTextLayoutManager: true)
            (view.textLayoutManager?.textContentManager as? NSTextContentStorage)?.delegate =
                context.coordinator.display
            view.delegate = context.coordinator
            view.isEditable = false
            view.linkTextAttributes = MarkdownStyler.linkAppearance
            view.usesFindBar = true
            view.isIncrementalSearchingEnabled = true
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
            // The Scrubber stands in for it.
            scroll.hasVerticalScroller = false
            scroll.contentView.postsBoundsChangedNotifications = true
            NotificationCenter.default.addObserver(
                context.coordinator, selector: #selector(Coordinator.scrolled),
                name: NSView.boundsDidChangeNotification, object: scroll.contentView)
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
            if update(storage, view.textLayoutManager, setText: { view.string = $0 }, context.coordinator) {
                scroll.needsLayout = true  // Reading Progress is restored once laid out
            }
            layout.show(notes: markup.notes(pageCommentColor: pageCommentColor))
        }
    }

    extension ArticleBody.Coordinator: NSTextViewDelegate {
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

        /// A link opens through the app, not the system's browser.
        func textView(_ view: NSTextView, clickedOnLink link: Any, at charIndex: Int) -> Bool {
            guard let url = link as? URL ?? (link as? String).flatMap({ URL(string: $0) }) else { return false }
            actions.open(url)
            return true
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

        @objc func scrolled(_ note: Notification) { actions.scroll() }

        @objc func scrollEnded(_ note: Notification) { actions.rest() }

        @objc func clicked(_ click: NSClickGestureRecognizer) {
            actions.tap(click.location(in: click.view))
        }
    }
#endif
