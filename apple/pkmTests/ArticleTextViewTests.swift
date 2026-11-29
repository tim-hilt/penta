import SwiftUI
import Testing

@testable import pkm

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

    private static let text = ArticleText(article: article)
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
            color: Rgb(r: 255, g: 255, b: 0), created: 0, comment: nil)
        let (layout, view) = try await open(markup: ArticleMarkup(highlights: [highlight], pageComments: []))
        layout.scroll(toOffset: range.location)

        let rect = try #require(layout.rect(of: range))
        let tapped = layout.offset(at: CGPoint(x: rect.midX, y: rect.midY))

        let shown = layout.visible(rect)
        #expect(bounds(of: view).contains(shown), "\(shown) in \(bounds(of: view))")
        #expect(tapped.map(range.contains) == true, "\(String(describing: tapped)) in \(range)")
    }

    // MARK: Hosting

    #if canImport(UIKit)
        /// Kept alive for the test run.
        private static var windows: [UIWindow] = []
    #endif

    private func bounds(of window: AnyObject) -> CGRect { CGRect(x: 0, y: 0, width: 400, height: 800) }

    /// An Article text view in a window, laid out, reopened at `offset` if there is one.
    private func open(at offset: Int? = nil, markup: ArticleMarkup? = nil) async throws -> (ArticleLayout, AnyObject) {
        let layout = ArticleLayout()
        layout.open(at: offset)
        let text = ArticleBody(
            id: "article", text: Self.text, layout: layout,
            images: ImageSource(add: { _ in nil }, read: { _ in nil }),
            markup: markup ?? ArticleMarkup(highlights: [], pageComments: []),
            actions: MarkupActions(highlight: { _ in }, comment: { _ in }, tap: { _ in }, rest: {}))
        let frame = CGRect(x: 0, y: 0, width: 400, height: 800)
        #if canImport(UIKit)
            let scene = try #require(UIApplication.shared.connectedScenes.compactMap { $0 as? UIWindowScene }.first)
            let window = UIWindow(windowScene: scene)
            window.frame = frame
            window.rootViewController = UIHostingController(rootView: text.ignoresSafeArea())
            window.makeKeyAndVisible()
            Self.windows.append(window)
        #else
            let window = NSWindow(contentRect: frame, styleMask: [.borderless], backing: .buffered, defer: false)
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
