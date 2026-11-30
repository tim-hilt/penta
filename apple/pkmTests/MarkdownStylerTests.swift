import Foundation
import Testing

@testable import pkm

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
