import Foundation
import Testing

@testable import penta

#if canImport(UIKit)
    import UIKit
#else
    import AppKit
#endif

/// Live Preview styling of a Description; the parsing itself is the core's.
@Suite struct MarkdownStylerTests {
    private func displayed(_ source: String, caret: Int?) -> String {
        let text = NSMutableAttributedString(string: source)
        MarkdownStyler.style(text, caret: caret)
        let paragraph = MarkerDisplay().paragraph(of: text)
        return paragraph
    }

    @Test func textTakesTheColoursItIsStyledWith() {
        let colors = TextColors(
            text: .red, secondary: .green, fence: .blue, theme: .named("butter"))
        let text = NSMutableAttributedString(string: "plain\n> quote\n- item")
        MarkdownStyler.style(text, caret: nil, colors: colors)
        func color(at offset: Int) -> PlatformColor? {
            text.attribute(.foregroundColor, at: offset, effectiveRange: nil) as? PlatformColor
        }
        #expect(color(at: 0) == .red)
        #expect(color(at: 8) == .green)  // quote
        #expect(color(at: 14) == .green)  // bullet marker
        #expect(MarkdownStyler.baseAttributes(colors)[.foregroundColor] as? PlatformColor == .red)
    }

    /// Wrapped lines of an item start where its text does, rendered or raw.
    @Test func listItemsHangTheirWrappedLinesAfterTheMarker() {
        let source = "- a\n  - b\n1. c"
        func indents(caret: Int?) -> [(first: CGFloat, head: CGFloat)] {
            let text = NSMutableAttributedString(string: source)
            MarkdownStyler.style(text, caret: caret)
            return [0, 4, 11].map { offset in
                let style = text.attribute(.paragraphStyle, at: offset, effectiveRange: nil) as? NSParagraphStyle
                return (style?.firstLineHeadIndent ?? 0, style?.headIndent ?? 0)
            }
        }
        func width(_ prefix: String) -> CGFloat {
            (prefix as NSString).size(withAttributes: [.font: MarkdownStyler.baseFont]).width
        }
        let rendered = indents(caret: nil)
        #expect(rendered.allSatisfy { $0.first == 0 })
        #expect(rendered.map(\.head) == [width("• "), width("  • "), width("1. ")])
        #expect(indents(caret: 0)[0].head == width("- "))
    }

    @Test func ligaturesShowAsGlyphsOfTheSameLengthOnLinesWithoutTheCaret() {
        let shown = displayed("a -> b\nc ==> d", caret: 0)  // caret in line one
        #expect(shown.hasPrefix("a -> b\n"))
        #expect(shown.utf16.count == "a -> b\nc ==> d".utf16.count)
        #expect(shown.contains("⟹"))
        #expect(displayed("a -> b `c->d`", caret: nil).contains("→"))
        #expect(!displayed("`c->d`", caret: nil).contains("→"))
    }

    @Test func livePreviewStylesAgainOnlyWhenTheTextOrTheCaretsRawRangeChanges() {
        var preview = LivePreview()
        let text = NSMutableAttributedString(string: "# One\ntwo")
        var styled: [Bool] = []
        for caret in [0, 3, 7, nil, nil] {  // a line, the same, another, focus left, again
            styled.append(preview.style(text, caret: caret, images: nil))
        }
        text.append(NSAttributedString(string: "!"))
        styled.append(preview.style(text, caret: nil, images: nil))
        #expect(styled == [true, false, true, true, false, true])
    }
}

extension MarkerDisplay {
    fileprivate func paragraph(of text: NSAttributedString) -> String {
        let storage = NSTextContentStorage()
        storage.textStorage?.setAttributedString(text)
        let range = NSRange(location: 0, length: text.length)
        return textContentStorage(storage, textParagraphWith: range)?.attributedString.string ?? text.string
    }
}
