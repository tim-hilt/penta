import Foundation
import SwiftUI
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

    @Test func codeIsDrawnInHackMatchedToTheTitlesFont() {
        let large = PlatformFont.boldSystemFont(ofSize: 34)
        let title = AttributedString(title: "a `b`", font: large)
        let code = title.runs.first { String(title[$0.range].characters) == "b" }
        #expect(code?.font == CodeFont.swiftUI(for: large, bold: false, italic: false).font)
        #expect(CodeFont.font(for: large).fontName == "Hack-Regular")
        #expect(CodeFont.font(for: large).pointSize > 30)
        #expect(title.runs.first?.font == nil)  // the text before keeps the text font
    }

    /// What `view` draws, as pixels.
    @MainActor private func drawn(_ view: some View) throws -> [UInt8] {
        let renderer = ImageRenderer(content: view.foregroundStyle(.black).padding().background(.white))
        let image = try #require(renderer.cgImage)
        let context = try #require(
            CGContext(
                data: nil, width: image.width, height: image.height, bitsPerComponent: 8,
                bytesPerRow: image.width * 4, space: CGColorSpaceCreateDeviceRGB(),
                bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue))
        context.draw(image, in: CGRect(x: 0, y: 0, width: image.width, height: image.height))
        let data = try #require(context.data).assumingMemoryBound(to: UInt8.self)
        return Array(UnsafeBufferPointer(start: data, count: image.width * image.height * 4))
    }

    @MainActor @Test func boldItalicAndBoldItalicCodeLookApartFromRegularCode() throws {
        let titles = ["`abc`", "**`abc`**", "*`abc`*", "***`abc`***"]
        let looks = try titles.map { try drawn(TitleText(title: $0)) }
        #expect(Set(looks).count == 4)
    }

    @MainActor @Test func codeInABoldTitleIsBold() throws {
        #expect(try drawn(TitleText(title: "`abc`").font(.body.bold())) != drawn(TitleText(title: "`abc`")))
    }
}
