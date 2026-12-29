import Foundation
import Testing

@testable import penta

/// A Title drawn with its Inline formatting; the parsing itself is the core's.
@Suite struct TitleFormattingTests {
    @Test func removedMarkersLeaveTheTextBetweenThem() {
        let title = AttributedString(title: "a *b* **c** `d` 😀")
        #expect(String(title.characters) == "a b c d 😀")
    }

    @Test func ligaturesAreDrawnAsOneGlyphWhereMarkersAreRemoved() {
        #expect(String(AttributedString(title: "a -> *b* `c->d`").characters) == "a → b c->d")
        #expect(String(AttributedString(title: "a -> b", markers: .hidden).characters) == "a -> b")
    }

    @Test func shownMarkersKeepTheTextAsTyped() {
        let title = AttributedString(title: "a *b* **c**", markers: .shown)
        #expect(String(title.characters) == "a *b* **c**")
    }

    @Test func hiddenMarkersKeepTheLengthForAnEditor() {
        let title = AttributedString(title: "*b*", markers: .hidden)
        #expect(String(title.characters) == "*b*")
    }

    @Test func nestedFormattingAddsUp() {
        let title = AttributedString(title: "***x***")
        #expect(title.runs.first?.inlinePresentationIntent == [.emphasized, .stronglyEmphasized])
    }

    @Test func unmatchedMarkersStayText() {
        #expect(String(AttributedString(title: "2 * 3").characters) == "2 * 3")
    }

    @Test func aMarkdownLinkShowsItsTextPlainUnlessClickable() {
        let title = AttributedString(title: "see [docs](https://x.y) now")
        #expect(String(title.characters) == "see docs now")
        #expect(title.runs.allSatisfy { $0.underlineStyle == nil && $0.link == nil })
    }

    @Test func aLinkBehindHiddenMarkersIsPlain() {
        let title = AttributedString(title: "see [docs](https://x.y)", markers: .hidden)
        #expect(title.runs.allSatisfy { $0.underlineStyle == nil && $0.link == nil })
    }

    @Test func aClickableLinkOpensItsPage() {
        let title = AttributedString(title: "[docs](https://x.y)", links: .clickable)
        #expect(title.runs.first?.link?.absoluteString == "https://x.y")
        #expect(title.runs.first?.underlineStyle == .single)
        #expect(title.runs.first?.foregroundColor == nil)
    }

    @Test func aBareAddressIsALinkToItself() {
        let title = AttributedString(title: "go https://x.y.", links: .clickable)
        let run = title.runs.first { $0.link != nil }
        #expect(run.map { String(title[$0.range].characters) } == "https://x.y")
        #expect(run?.link?.absoluteString == "https://x.y")
    }

    @Test func plainLinksAreJustTheirText() {
        let title = AttributedString(title: "[docs](https://x.y) https://z.w", links: .plain)
        #expect(String(title.characters) == "docs https://z.w")
        #expect(title.runs.allSatisfy { $0.underlineStyle == nil && $0.link == nil })
    }

    @Test func aFocusedFieldShowsLinksAsTyped() {
        let title = AttributedString(title: "[docs](https://x.y)", markers: .shown)
        #expect(String(title.characters) == "[docs](https://x.y)")
        #expect(title.runs.allSatisfy { $0.underlineStyle == nil && $0.link == nil })
    }

    @Test func hiddenMarkersOfALinkKeepTheLength() {
        let title = AttributedString(title: "[a](u)", markers: .hidden)
        #expect(String(title.characters) == "[a](u)")
    }

    @Test func codeIsDrawnInHackAndEmphasisOfItsOuterSpansIsSynthesised() {
        let title = AttributedString(title: "a `b` **`c`** *`d`* ***`e`***")
        let code = CodeFont(for: .preferredFont(forTextStyle: .body))
        let runs = title.runs.filter { "bcde".contains(String(title[$0.range].characters)) }
        func slant(_ run: AttributedString.Runs.Run) -> CGFloat? {
            #if canImport(UIKit)
                run.uiKit.obliqueness
            #else
                run.appKit.obliqueness
            #endif
        }
        let regular = code.swiftUI(bold: false, italic: false).font
        let bold = code.swiftUI(bold: true, italic: false).font
        #expect(runs.count == 4)
        #expect(regular != nil && bold != nil && regular != bold)
        #expect(runs.map(\.font) == [regular, bold, regular, bold])
        #expect(runs.map { slant($0) != nil } == [false, false, true, true])
        #expect(title.runs.first?.font == nil)  // the text before keeps the text font
    }
}
