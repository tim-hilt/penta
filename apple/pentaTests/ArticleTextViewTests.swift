import SwiftUI
import Testing

@testable import penta

#if canImport(UIKit)
    import UIKit
#else
    import AppKit
#endif

/// The Reader's text view, hosted in a window, on an Article of thousands of linked paragraphs.
@MainActor @Suite struct ArticleTextViewTests {
    private static let paragraphs = 4000
    private static let article = (0..<paragraphs).map {
        "Paragraph \($0) has [a link](https://example.com/\($0)) and enough further words to wrap over a few lines.\n\n"
    }.joined()

    private static let text = ArticleText.new(article: article)
    private static let shown = text.text() as NSString

    /// Where the paragraph is in the Article Text, which the Reader shows.
    private static func offset(ofParagraph index: Int) -> Int {
        shown.range(of: "Paragraph \(index) ").location
    }

    @Test func openingLaysOutOnlyPartOfTheText() async throws {
        let (layout, _) = try await open()

        let manager = try #require(layout.manager)
        var laidOut = 0
        manager.enumerateTextLayoutFragments(from: manager.documentRange.location, options: []) { fragment in
            if fragment.state == .layoutAvailable { laidOut += 1 }
            return laidOut < 1000 && fragment.layoutFragmentFrame.minY < 50_000
        }
        #expect(laidOut > 0 && laidOut < 500, "\(laidOut) of \(Self.paragraphs) paragraphs")
    }

    @Test func openingAndRestoringReadingProgressNearTheEndStayWithinTheBudget() async throws {
        let target = Self.offset(ofParagraph: Self.paragraphs - 60)
        let clock = ContinuousClock()
        var shown: (ArticleLayout, AnyObject)?
        let took = try await clock.measure { shown = try await open(at: target) }

        print("opening an Article of \(Self.shown.length) UTF-16 units near its end: \(took)")
        #expect(took < .seconds(10))
        let top = try #require(shown?.0.topOffset())
        #expect(abs(top - target) < 500, "at \(top), wanted \(target)")
    }

    @Test func readingProgressSavedFarDownReopensAtTheSameLine() async throws {
        let (first, _) = try await open()
        first.scroll(toOffset: Self.offset(ofParagraph: 2500))
        let saved = try #require(first.offsetToSave())
        #expect(abs(saved - Self.offset(ofParagraph: 2500)) < 200)

        let (second, _) = try await open(at: saved)

        #expect(second.topOffset() == saved)
    }

    @Test func aTapOnAHighlightFarDownLandsOnIt() async throws {
        let start = Self.offset(ofParagraph: 3000) + 10
        let range = NSRange(location: start, length: 20)
        let highlight = ArticleHighlight(
            id: "h", start: UInt64(range.location), end: UInt64(NSMaxRange(range)), quotedText: "",
            color: ArticleColor(r: 255, g: 255, b: 0), created: 0, comment: nil)
        let (layout, _) = try await open(markup: ArticleMarkup(highlights: [highlight], pageComments: []))
        layout.scroll(toOffset: range.location)

        let rect = try #require(layout.rect(of: range))
        let tapped = layout.offset(at: CGPoint(x: rect.midX, y: rect.midY))

        let shown = layout.visible(rect)
        #expect(Self.frame.contains(shown), "\(shown) in \(Self.frame)")
        #expect(tapped.map(range.contains) == true, "\(String(describing: tapped)) in \(range)")
    }

    /// The system find bar: it scrolls to a match without selecting it (on macOS, searching
    /// incrementally, until it closes); ⌘G and ⇧⌘G of the macOS Find menu step through the matches.
    @Test func theFindBarScrollsToMatchesFarDownGoingAround() async throws {
        let (layout, _) = try await open()
        // Paragraphs 399 and 3990 to 3999.
        func isShown(_ paragraph: Int) -> Bool {
            let match = NSRange(location: Self.offset(ofParagraph: paragraph), length: 13)
            return layout.rect(of: match).map { Self.frame.contains(layout.visible($0)) } ?? false
        }
        // The search runs on a background queue.
        func shows(paragraph: Int, polls: Int = 200) async throws -> Bool {
            for _ in 0..<polls {
                if isShown(paragraph) { return true }
                try await Task.sleep(for: .milliseconds(50))
            }
            return false
        }

        layout.presentFind(prefilling: "Paragraph 399")
        #expect(try await shows(paragraph: 399))
        #if os(macOS)
            // The first step makes the system search the whole text; on a busy machine it drops that step.
            // Once one has moved the view it has every match, and steps at once: go around to a known match.
            for _ in 0..<10 where !isShown(3990) {
                layout.findNext()
                _ = try await shows(paragraph: 3990, polls: 20)
            }
            for _ in 0..<10 where !isShown(399) { layout.findNext() }
            try #require(isShown(399))

            layout.findPrevious()
            #expect(try await shows(paragraph: 3999))
            layout.findNext()
            #expect(try await shows(paragraph: 399))
            layout.findNext()
            #expect(try await shows(paragraph: 3990))
        #endif
    }

    // MARK: Markup changes

    /// A text view with the Article set, no window: what `ArticleBody.update` does to it.
    @MainActor private final class Shown {
        let body: ArticleBody
        let coordinator: ArticleBody.Coordinator
        #if canImport(UIKit)
            let view = UITextView(usingTextLayoutManager: true)
        #else
            let view = NSTextView(usingTextLayoutManager: true)
        #endif

        init(_ text: ArticleText, open: @escaping (URL) -> Void = { _ in }) {
            body = ArticleBody(
                id: "article", text: text, layout: ArticleLayout(),
                images: AttachmentSource(add: { _ in nil }, read: { _ in nil }),
                markup: ArticleMarkup(highlights: [], pageComments: []),
                actions: MarkupActions(highlight: { _ in }, comment: { _ in }, tap: { _ in }, rest: {}, open: open))
            coordinator = body.makeCoordinator()
            show(ArticleMarkup(highlights: [], pageComments: []))
        }

        var storage: NSTextStorage {
            #if canImport(UIKit)
                view.textStorage
            #else
                view.textStorage!
            #endif
        }

        /// Updates the view with `markup`, on the Article `id` if given; how long it took.
        @discardableResult func show(_ markup: ArticleMarkup, on id: String? = nil) -> Duration {
            let next = ArticleBody(
                id: id ?? body.id, text: body.text, layout: body.layout, images: body.images, markup: markup,
                actions: body.actions)
            return ContinuousClock().measure {
                #if canImport(UIKit)
                    _ = next.update(storage, view.textLayoutManager, setText: { view.text = $0 }, coordinator)
                #else
                    _ = next.update(storage, view.textLayoutManager, setText: { view.string = $0 }, coordinator)
                #endif
            }
        }

        /// What is drawn at `offset`: the text's attributes with the rendering attributes over them.
        func appearance(at offset: Int) -> NSDictionary {
            var drawn = storage.attributes(at: offset, effectiveRange: nil)
            let manager = view.textLayoutManager!
            let location = manager.location(manager.documentRange.location, offsetBy: offset)!
            manager.enumerateRenderingAttributes(from: location, reverse: false) { _, attributes, _ in
                drawn.merge(attributes) { _, over in over }
                return false
            }
            return drawn as NSDictionary
        }
    }

    private static func highlight(_ range: NSRange) -> ArticleHighlight {
        ArticleHighlight(
            id: "h", start: UInt64(range.location), end: UInt64(NSMaxRange(range)), quotedText: "",
            color: ArticleColor(r: 255, g: 255, b: 0), created: 0, comment: nil)
    }

    private static let codeArticle = ArticleText.new(article: "Before.\n\n```\nlet x = 1\nlet y = 2\n```\n\nAfter.\n")

    @Test func addingThenRemovingAHighlightOverACodeBlockLeavesTheTextAsItWas() {
        let shown = Shown(Self.codeArticle)
        let text = Self.codeArticle.text() as NSString
        let code = text.range(of: "let x")
        let range = NSRange(location: code.location - 3, length: 12)
        let before = (0..<text.length).map { shown.appearance(at: $0) }

        shown.show(ArticleMarkup(highlights: [Self.highlight(range)], pageComments: []))
        #expect(shown.appearance(at: code.location) != before[code.location])
        shown.show(ArticleMarkup(highlights: [], pageComments: []))

        #expect((0..<text.length).map { shown.appearance(at: $0) } == before)
    }

    @Test func aCommentGainsItsDottedUnderlineWhenAddedAndLosesItWhenRemoved() throws {
        let shown = Shown(Self.codeArticle)
        let text = Self.codeArticle.text() as NSString
        let spot = text.range(of: "After").location + 2
        let comment = ArticleMarkup(
            highlights: [], pageComments: [ArticleComment(id: "c", offset: UInt64(spot), created: 0, text: "hm")])
        let underline = NSAttributedString.Key.underlineStyle

        shown.show(comment)
        let range = try #require(comment.range(of: .comment("c"), length: text.length))
        #expect(shown.appearance(at: range.location)[underline] != nil)
        shown.show(ArticleMarkup(highlights: [], pageComments: []))
        #expect(shown.appearance(at: range.location)[underline] == nil)
    }

    #if canImport(UIKit)
        /// UIKit draws rendering attributes only as it lays text out, so Markup added over text on screen must
        /// make it redraw.
        @Test func aHighlightAddedOverTextOnScreenIsDrawnAtOnce() async throws {
            let shown = Shown(Self.codeArticle)
            let scene = try #require(UIApplication.shared.connectedScenes.compactMap { $0 as? UIWindowScene }.first)
            let window = UIWindow(windowScene: scene)
            window.frame = Self.frame
            window.backgroundColor = .white
            window.overrideUserInterfaceStyle = .light
            shown.view.frame = window.bounds
            window.addSubview(shown.view)
            window.makeKeyAndVisible()
            TestWindows.keep(window)
            func yellowPixels() async throws -> Int {
                try await Task.sleep(for: .milliseconds(50))
                window.layoutIfNeeded()
                let image = UIGraphicsImageRenderer(bounds: CGRect(x: 0, y: 0, width: 400, height: 60)).image { _ in
                    window.drawHierarchy(in: window.bounds, afterScreenUpdates: true)
                }
                return Self.count(in: image) { r, g, b in r > 200 && g > 200 && b < 170 }
            }
            #expect(try await yellowPixels() == 0)

            let before = (Self.codeArticle.text() as NSString).range(of: "Before")
            shown.show(ArticleMarkup(highlights: [Self.highlight(before)], pageComments: []))

            #expect(try await yellowPixels() > 100)
        }

        /// How many pixels of `image` have a color that `matches`, in 0...255 sRGB components.
        private static func count(in image: UIImage, _ matches: (Int, Int, Int) -> Bool) -> Int {
            guard let cg = image.cgImage else { return 0 }
            let (width, height) = (cg.width, cg.height)
            var pixels = [UInt8](repeating: 0, count: width * height * 4)
            let drawn = pixels.withUnsafeMutableBytes { bytes -> Bool in
                guard
                    let context = CGContext(
                        data: bytes.baseAddress, width: width, height: height, bitsPerComponent: 8,
                        bytesPerRow: width * 4, space: CGColorSpace(name: CGColorSpace.sRGB)!,
                        bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)
                else { return false }
                context.draw(cg, in: CGRect(x: 0, y: 0, width: width, height: height))
                return true
            }
            guard drawn else { return 0 }
            return stride(from: 0, to: pixels.count, by: 4).count {
                matches(Int(pixels[$0]), Int(pixels[$0 + 1]), Int(pixels[$0 + 2]))
            }
        }
    #endif

    @Test func onlyHighlightsWithACommentAndCommentsOnASpotShowAnIcon() {
        let plain = Self.highlight(NSRange(location: 0, length: 3))
        var commented = Self.highlight(NSRange(location: 5, length: 3))
        commented = ArticleHighlight(
            id: "k", start: commented.start, end: commented.end, quotedText: "", color: commented.color, created: 0,
            comment: "why")
        let spot = ArticleComment(id: "c", offset: 9, created: 0, text: "hm")

        let notes = ArticleMarkup(highlights: [plain, commented], pageComments: [spot]).notes(
            pageCommentColor: RGB(0, 1, 0))

        #expect(notes.map(\.target) == [.highlight("k"), .comment("c")])
        #expect(notes.map(\.offset) == [5, 9])
        #expect(notes.map(\.color) == [RGB(commented.color), RGB(0, 1, 0)])
    }

    @Test func aLinkIsUnderlinedAndACommentsDottedUnderlineWinsWhereTheyOverlap() throws {
        let article = ArticleText.new(article: "Go [there](https://example.com) now.\n")
        let text = article.text() as NSString
        let link = text.range(of: "there")
        let underline = NSAttributedString.Key.underlineStyle
        let shown = Shown(article)

        #expect(shown.appearance(at: link.location)[underline] as? Int == NSUnderlineStyle.single.rawValue)

        let comment = ArticleMarkup(
            highlights: [],
            pageComments: [ArticleComment(id: "c", offset: UInt64(link.location + 1), created: 0, text: "hm")])
        shown.show(comment)
        let range = try #require(comment.range(of: .comment("c"), length: text.length))
        #expect(
            shown.appearance(at: range.location)[underline] as? Int
                == NSUnderlineStyle.patternDot.union(.single).rawValue)
    }

    @Test func aBareAddressIsALinkInTheTextColour() throws {
        let article = ArticleText.new(article: "Go to https://example.com/a, now.\n")
        let text = article.text() as NSString
        let address = text.range(of: "https://example.com/a")
        let shown = Shown(article)
        let appearance = shown.appearance(at: address.location)

        #expect(appearance[NSAttributedString.Key.link] != nil)
        #expect(appearance[NSAttributedString.Key.underlineStyle] as? Int == NSUnderlineStyle.single.rawValue)
        #expect(shown.appearance(at: 0)[NSAttributedString.Key.link] == nil)
        #expect(shown.appearance(at: address.location + address.length)[NSAttributedString.Key.link] == nil)
    }

    #if !canImport(UIKit)
        @Test func aClickOnALinkIsHandedToTheAppNotTheSystem() {
            var opened: [URL] = []
            let shown = Shown(Self.text, open: { opened.append($0) })
            let url = URL(string: "https://example.com/1")!

            let handled = shown.coordinator.textView(shown.view, clickedOnLink: url, at: 0)

            #expect(handled)
            #expect(opened == [url])
        }
    #endif

    @Test func anotherArticleShowsNoneOfTheFormerOnesMarkup() {
        let shown = Shown(Self.codeArticle)
        let text = Self.codeArticle.text() as NSString
        let code = text.range(of: "let x")
        let before = shown.appearance(at: code.location)
        shown.show(ArticleMarkup(highlights: [Self.highlight(code)], pageComments: []))

        shown.show(ArticleMarkup(highlights: [], pageComments: []), on: "another")

        #expect(shown.appearance(at: code.location) == before)
    }

    @Test func aMarkupChangeOnALongArticleIsMuchQuickerThanRestylingIt() {
        let shown = Shown(Self.text)
        let range = NSRange(location: Self.offset(ofParagraph: 3000) + 10, length: 20)
        let restyle = ContinuousClock().measure {
            MarkdownStyler.style(shown.storage, caret: nil, images: shown.coordinator.pictures)
        }

        let change = shown.show(ArticleMarkup(highlights: [Self.highlight(range)], pageComments: []))

        print("markup change: \(change), full restyle: \(restyle)")
        #expect(change < restyle / 10)
    }

    @Test func scrubbingScrollsToAFractionOfTheArticle() async throws {
        let (layout, window) = try await open()
        withExtendedLifetime(window) {
            #expect(layout.scrubFraction == 0)
            layout.scrub(to: 0.5)
            #expect(abs((layout.scrubFraction ?? 0) - 0.5) < 0.02)
            #expect(layout.scrubLabel?.name == 0.5.formatted(.percent.precision(.fractionLength(0))))
            layout.scrub(to: 1)
            #expect(layout.scrubFraction == 1)
        }
    }

    // MARK: Hosting

    /// The window the text view fills.
    private static let frame = CGRect(x: 0, y: 0, width: 400, height: 800)

    /// An Article text view in a window, laid out, reopened at `offset` if there is one.
    private func open(at offset: Int? = nil, markup: ArticleMarkup? = nil) async throws -> (ArticleLayout, AnyObject) {
        let layout = ArticleLayout()
        layout.open(at: offset)
        let text = ArticleBody(
            id: "article", text: Self.text, layout: layout,
            images: AttachmentSource(add: { _ in nil }, read: { _ in nil }),
            markup: markup ?? ArticleMarkup(highlights: [], pageComments: []),
            actions: MarkupActions(highlight: { _ in }, comment: { _ in }, tap: { _ in }, rest: {}, open: { _ in }))
        #if canImport(UIKit)
            let scene = try #require(UIApplication.shared.connectedScenes.compactMap { $0 as? UIWindowScene }.first)
            let window = UIWindow(windowScene: scene)
            window.frame = Self.frame
            window.rootViewController = UIHostingController(rootView: text.ignoresSafeArea())
            window.makeKeyAndVisible()
            TestWindows.keep(window)
        #else
            let window = NSWindow(contentRect: Self.frame, styleMask: [.borderless], backing: .buffered, defer: false)
            window.contentView = NSHostingView(rootView: text)
            window.orderFrontRegardless()
        #endif
        for round in 0..<100 where round < 5 || layout.manager == nil || (offset != nil && layout.topOffset() == nil) {
            try await Task.sleep(for: .milliseconds(20))
            #if canImport(UIKit)
                window.layoutIfNeeded()
            #else
                window.contentView?.layoutSubtreeIfNeeded()
                window.contentView?.displayIfNeeded()
            #endif
        }
        return (layout, window)
    }
}
