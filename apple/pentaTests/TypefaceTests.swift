import CoreText
import Foundation
import Testing

@testable import penta

/// The `TextMeasurer` the core gets and the glyph outlines the renderer draws, from the
/// bundled typefaces. Expected numbers are read from the font files themselves (hmtx and
/// glyf tables), not computed the way the code does.
@Suite struct TypefaceTests {
    private func typefaces() throws -> Typefaces { try #require(Typefaces.shared) }
    private func font() throws -> Typeface { try typefaces().handDrawn }

    // MARK: Measuring

    @Test func theTypefacesAreBundled() {
        #expect(Typefaces.shared != nil)
    }

    @Test func aGlyphIsAsWideAsTheFontSaysItsAdvanceIs() throws {
        let font = try typefaces()

        // Advances in the font's 1000 units per em: space 400, "l" 225.
        #expect(font.lineWidth(text: " ", font: .handDrawn, fontSize: 1000) == 400)
        #expect(font.lineWidth(text: "l", font: .handDrawn, fontSize: 1000) == 225)
        #expect(abs(font.lineWidth(text: "l", font: .handDrawn, fontSize: 20) - 4.5) < 1e-6)
    }

    @Test func widthGrowsWithTheLengthAndTheSizeOfTheText() throws {
        let font = try typefaces()

        #expect(font.lineWidth(text: "", font: .handDrawn, fontSize: 20) == 0)
        #expect(
            font.lineWidth(text: "ll", font: .handDrawn, fontSize: 20)
                > font.lineWidth(text: "l", font: .handDrawn, fontSize: 20))
        let (small, large) = (
            font.lineWidth(text: "Hello", font: .handDrawn, fontSize: 10),
            font.lineWidth(text: "Hello", font: .handDrawn, fontSize: 40)
        )
        #expect(abs(large - 4 * small) < 1e-6)
    }

    @Test func codeIsAsWideAsHacksAdvance() throws {
        // "l" advances 1233 of 2048 units per em in Hack's hmtx table.
        let width = try typefaces().lineWidth(text: "l", font: .code, fontSize: 2048)
        #expect(abs(width - 1233) < 1e-3)
        #expect(abs(try typefaces().lineWidth(text: "llll", font: .code, fontSize: 2048) - 4 * 1233) < 1e-2)
    }

    @Test func widthsGrowLinearlyWithTheFontSizeInEveryFont() throws {
        let typefaces = try typefaces()
        let text = "Hello, world! Illegal fi"

        for font in [Font.handDrawn, .normal, .code] {
            let unit = typefaces.lineWidth(text: text, font: font, fontSize: 1)
            #expect(unit > 0)
            for size in [8.0, 13, 17, 20, 28, 36, 100, 400] {
                let width = typefaces.lineWidth(text: text, font: font, fontSize: size)
                #expect(abs(width - unit * size) < 1e-6 * size, "\(font) at \(size)")
            }
        }
    }

    @Test func normalTextIsSetInSanFranciscoAtTheSpacingOfBodyText() throws {
        // At the body size of 17 points, as wide as CoreText sets the system font there.
        let width = try typefaces().lineWidth(text: "Hello, world! Illegal", font: .normal, fontSize: 17)
        let system = CTFontCreateUIFontForLanguage(.system, 17, nil)!
        let line = CTLineCreateWithAttributedString(
            NSAttributedString(string: "Hello, world! Illegal", attributes: [.font: system]))
        #expect(abs(width - CTLineGetTypographicBounds(line, nil, nil, nil)) < 1e-3)
    }

    // MARK: Text views

    @Test func aTextViewSetsEveryFontAsWideAsTheCanvasMeasuresIt() throws {
        let typefaces = try typefaces()
        let text = "Hello, world! Illegal fi"

        for font in [Font.handDrawn, .normal, .code] {
            for size in [8.0, 13, 17, 20, 28, 36, 100, 400] {
                let attributes = typefaces.typeface(for: font).textAttributes(size: size)
                let line = CTLineCreateWithAttributedString(NSAttributedString(string: text, attributes: attributes))
                let viewWidth = CTLineGetTypographicBounds(line, nil, nil, nil)
                let canvasWidth = typefaces.lineWidth(text: text, font: font, fontSize: size)
                #expect(abs(viewWidth - canvasWidth) < 1e-3 * size, "\(font) at \(size)")
            }
        }
    }

    // MARK: Outlines

    @Test func codeOutlinesAreHacksOwn() throws {
        let layout = try typefaces().code.layout(of: "l")
        let outline = try #require(layout.glyphs.first?.outline)

        // "l" spans x 180...1054 and y -8...1556 of 2048 units per em (glyf table).
        let xs = stride(from: 0, to: outline.coords.count, by: 2).map { outline.coords[$0] }
        let ys = stride(from: 1, to: outline.coords.count, by: 2).map { outline.coords[$0] }
        #expect(abs(xs.min()! - 87.89) < 0.1 && abs(xs.max()! - 514.65) < 0.1)
        #expect(abs(ys.min()! - -759.77) < 0.1 && abs(ys.max()! - 3.91) < 0.1)
        #expect(abs(layout.width - 602.05) < 0.01)
    }

    @Test func normalTextIsDrawnAsWideAsItIsMeasured() throws {
        let typefaces = try typefaces()
        let layout = typefaces.normal.layout(of: "Hello")

        #expect(layout.glyphs.count == 5)
        #expect(layout.glyphs.last!.x < layout.width)
        let measured = typefaces.lineWidth(text: "Hello", font: .normal, fontSize: Typeface.designSize)
        #expect(abs(Double(layout.width) - measured) < 1e-3)
    }

    @Test func aGlyphsOutlineIsTheFontsOwnWithYPointingDown() throws {
        let layout = try font().layout(of: "l")
        let outline = try #require(layout.glyphs.first?.outline)

        // "l" spans x 52...171 and y -20...825 above the baseline (glyf table).
        let xs = stride(from: 0, to: outline.coords.count, by: 2).map { outline.coords[$0] }
        let ys = stride(from: 1, to: outline.coords.count, by: 2).map { outline.coords[$0] }
        #expect(abs(xs.min()! - 52) < 1)
        #expect(abs(xs.max()! - 171) < 1)
        #expect(abs(ys.min()! - -825) < 1, "the top of the glyph is above the baseline: negative y")
        #expect(abs(ys.max()! - 20) < 1)
        #expect(layout.width == 225)
    }

    @Test func glyphsFollowEachOtherByTheirAdvance() throws {
        let layout = try font().layout(of: "l l")

        #expect(layout.glyphs.count == 2, "a space has no outline")
        #expect(layout.glyphs[0].x == 0)
        #expect(layout.glyphs[1].x == 225 + 400, "after \"l\" and the space")
    }

    @Test func anOutlineIsMadeOncePerGlyph() throws {
        let font = try #require(Typefaces(bundle: Bundle(for: Typeface.self))).handDrawn

        _ = font.layout(of: "lll")
        #expect(font.cachedGlyphCount == 1)
        _ = font.layout(of: "llll")
        #expect(font.cachedGlyphCount == 1, "drawn again, not made again")
        _ = font.layout(of: "H")
        #expect(font.cachedGlyphCount == 2)
    }

    @Test func charactersTheFontLacksComeFromAFallbackFont() throws {
        let layout = try font().layout(of: "日")

        #expect(!layout.glyphs.isEmpty)
        #expect(layout.width > 0)
    }

    @Test func aLineOfTextIsOnePathInSceneCoordinates() throws {
        let font = try font()
        // "l" at 100 units per em ... drawn at size 100 with its anchor at (500, 300),
        // left-aligned: x from 500 + 5.2 to 500 + 17.1 (design 52...171 / 10).
        let line = GeometryTextLine(
            element: 0, version: 1, partIndex: 0, color: 0, opacity: 1, fontSize: 100, font: 0, align: 0,
            x: 500, y: 300, angle: 0, textStart: 0, textLength: 1)
        let path = TextLineOutline.path(of: line, text: "l", typeface: font)
        let xs = stride(from: 0, to: path.coords.count, by: 2).map { path.coords[$0] }
        let ys = stride(from: 1, to: path.coords.count, by: 2).map { path.coords[$0] }

        #expect(abs(xs.min()! - 505.2) < 0.1 && abs(xs.max()! - 517.1) < 0.1)
        #expect(abs(ys.min()! - (300 - 82.5)) < 0.1 && abs(ys.max()! - 302) < 0.1)

        // Right-aligned, the line ends at the anchor: its advance is 22.5.
        var right = line
        right.align = GeometryTextAlign.right.rawValue
        let rightPath = TextLineOutline.path(of: right, text: "l", typeface: font)
        let rightXs = stride(from: 0, to: rightPath.coords.count, by: 2).map { rightPath.coords[$0] }
        #expect(abs(rightXs.min()! - (500 - 22.5 + 5.2)) < 0.1)

        // Turned a quarter clockwise about the anchor, "up" points right.
        var turned = line
        turned.angle = .pi / 2
        let turnedPath = TextLineOutline.path(of: turned, text: "l", typeface: font)
        let turnedXs = stride(from: 0, to: turnedPath.coords.count, by: 2).map { turnedPath.coords[$0] }
        #expect(abs(turnedXs.max()! - 582.5) < 0.2, "the top of the glyph is now to the right of the anchor")
    }
}
