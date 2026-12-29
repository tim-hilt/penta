import CoreText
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

    @Test func markersAndQuotesAreSecondary() {
        let text = NSMutableAttributedString(string: "plain\n> quote\n- item")
        MarkdownStyler.style(text, caret: nil)
        func color(at offset: Int) -> PlatformColor? {
            text.attribute(.foregroundColor, at: offset, effectiveRange: nil) as? PlatformColor
        }
        #expect(color(at: 0) == .label)
        #expect(color(at: 8) == .secondaryLabel)  // quote
        #expect(color(at: 14) == .secondaryLabel)  // bullet marker
        #expect(MarkdownStyler.baseAttributes[.foregroundColor] as? PlatformColor == .label)
    }

    /// A rendered link is the text's own colour and underlined, an Item Link just the same; raw, it is plain.
    @Test(arguments: ["https://example.com/a", "penta://tasks/1"])
    func aRenderedLinkIsUnderlinedInTheTextColourAndPlainWhenRaw(address: String) {
        let source = "see [here](\(address)) now"
        let word = (source as NSString).range(of: "here")
        func attributes(caret: Int?) -> [NSAttributedString.Key: Any] {
            let text = NSMutableAttributedString(string: source)
            MarkdownStyler.style(text, caret: caret)
            return text.attributes(at: word.location, effectiveRange: nil)
        }
        let rendered = attributes(caret: nil)
        #expect((rendered[.link] as? URL)?.absoluteString == address)
        #expect(rendered[.underlineStyle] as? Int == NSUnderlineStyle.single.rawValue)
        #expect(rendered[.foregroundColor] as? PlatformColor == .label)
        let raw = attributes(caret: 0)
        #expect(raw[.link] == nil && raw[.underlineStyle] == nil)
    }

    /// A bare address is a link like `[text](address)`: rendered underlined, raw on the caret line.
    @Test func aBareAddressIsAlsoALinkWhenRenderedAndPlainWhenRaw() {
        let source = "see https://example.com/a. now"
        let address = (source as NSString).range(of: "https://example.com/a")
        func attributes(caret: Int?) -> [NSAttributedString.Key: Any] {
            let text = NSMutableAttributedString(string: source)
            MarkdownStyler.style(text, caret: caret)
            return text.attributes(at: address.location, effectiveRange: nil)
        }
        let rendered = attributes(caret: nil)
        #expect((rendered[.link] as? URL)?.absoluteString == "https://example.com/a")
        #expect(rendered[.underlineStyle] as? Int == NSUnderlineStyle.single.rawValue)
        let raw = attributes(caret: 0)
        #expect(raw[.link] == nil && raw[.underlineStyle] == nil)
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

    // MARK: Code

    private func styled(_ source: String, at offset: Int) -> [NSAttributedString.Key: Any] {
        let text = NSMutableAttributedString(string: source)
        MarkdownStyler.style(text, caret: nil)
        return text.attributes(at: offset, effectiveRange: nil)
    }

    private func font(_ attributes: [NSAttributedString.Key: Any]) -> PlatformFont? {
        attributes[.font] as? PlatformFont
    }

    @Test(arguments: ["a `b` c", "a\n```\nb\n```\nc"])
    func inlineAndFencedCodeAreInHack(source: String) {
        let offset = source.hasPrefix("a `") ? 3 : 6
        #expect(font(styled(source, at: offset))?.fontName == "Hack-Regular")
        #expect(font(styled(source, at: 0))?.fontName != "Hack-Regular")
    }

    @Test func codeLowercaseLettersAreAsTallAsTheTextsAround() throws {
        let code = try #require(font(styled("a `b` c", at: 3)))
        let text = MarkdownStyler.baseFont
        #expect(abs(code.xHeight - text.xHeight) / text.xHeight < 0.01)
        #expect(code.pointSize != text.pointSize)
    }

    @Test func codeInAHeadingMatchesTheHeadingsXHeight() throws {
        let source = "# a `b`"
        let code = try #require(font(styled(source, at: 5)))
        let heading = try #require(font(styled(source, at: 2)))
        #expect(abs(code.xHeight - heading.xHeight) / heading.xHeight < 0.01)
    }

    @Test func codeFollowsTheSizeOfTheTextAsDynamicTypeChangesIt() {
        let small = PlatformFont.systemFont(ofSize: 15)
        let large = PlatformFont.systemFont(ofSize: 30)
        let ratio = CodeFont.font(for: large).pointSize / CodeFont.font(for: small).pointSize
        // Not exactly 2: San Francisco's shapes change with size, and the x-heights follow.
        #expect(abs(ratio - 2) < 0.1)
    }

    @Test func boldItalicAndBoldItalicCodeTellApartFromRegularCode() {
        let regular = styled("`a`", at: 1)
        let bold = styled("**`a`**", at: 3)
        let italic = styled("*`a`*", at: 2)
        let both = styled("***`a`***", at: 4)
        func look(_ attributes: [NSAttributedString.Key: Any]) -> [CGFloat] {
            [attributes[.strokeWidth] as? CGFloat ?? 0, attributes[.obliqueness] as? CGFloat ?? 0]
        }
        let looks = [regular, bold, italic, both].map(look)
        #expect(Set(looks).count == 4)
        #expect(look(bold)[0] < 0 && look(bold)[1] == 0)
        #expect(look(italic)[0] == 0 && look(italic)[1] > 0)
        #expect(look(both)[0] < 0 && look(both)[1] > 0)
        #expect([bold, italic, both].allSatisfy { font($0)?.fontName == "Hack-Regular" })
    }

    @Test func codeInABoldHeadingIsBold() {
        #expect((styled("# a `b`", at: 5)[.strokeWidth] as? CGFloat ?? 0) < 0)
    }

    @Test func charactersHackLacksStillShowFromTheSystemsFonts() throws {
        let code = try #require(font(styled("`日`", at: 1)))
        let run = CTFontCreateForString(code, "日" as CFString, CFRange(location: 0, length: 1))
        #expect(CTFontCopyFamilyName(run) as String != "Hack")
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
