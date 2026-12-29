import CoreGraphics
import CoreText
import Foundation

/// The outline of one glyph in the font's design units (1000 per em), y
/// pointing down like the Scene's. `verbs` and `coords` are in the format of
/// the core's geometry (`GeometryVerb`); every contour is closed implicitly,
/// as fills treat their paths.
struct GlyphOutline {
    var verbs: [UInt8] = []
    var coords: [Float] = []
}

/// A line of text set in a typeface at the design size: each glyph's outline
/// at its position, and the line's advance width.
struct LineLayout {
    struct Glyph {
        var outline: GlyphOutline
        /// Where the glyph's origin is on the baseline.
        var x: Float
    }
    var glyphs: [Glyph] = []
    var width: Float = 0
}

/// One typeface with its own glyph cache: Excalifont, Hack or San Francisco. It measures
/// text for the core and hands the renderer glyph outlines, cached per glyph, so that
/// text is drawn as filled paths that stay sharp at any zoom (ADR-0008). Characters the
/// typeface lacks come from the system's fallback fonts.
///
/// Lines are laid out once at the design size, whatever the font size, and scaled:
/// widths grow linearly with the size. A typeface whose shapes and spacing change with
/// size (San Francisco) is laid out at one fixed optical size and tracking, so that the
/// text view can be set the same way (`textAttributes(size:)`).
final class Typeface: @unchecked Sendable {
    /// Units per em of the layouts: advances and outlines are in these.
    static let designSize: CGFloat = 1000

    private struct GlyphKey: Hashable {
        var font: String
        var glyph: CGGlyph
    }

    /// The typeface at the design size.
    private let font: CTFont
    /// Space added after every glyph, in design units.
    private let tracking: CGFloat
    /// Guards `glyphs`; the core may measure from another thread than the renderer draws on.
    private let lock = NSLock()
    private var glyphs: [GlyphKey: GlyphOutline] = [:]

    /// The typeface of the font file at `url`.
    convenience init?(url: URL?) {
        guard let url, let provider = CGDataProvider(url: url as CFURL), let graphicsFont = CGFont(provider)
        else { return nil }
        self.init(font: CTFontCreateWithGraphicsFont(graphicsFont, Self.designSize, nil, nil), tracking: 0)
    }

    /// San Francisco as body text sets it: the optical size and tracking of the default
    /// body size, however large the text is drawn.
    static func systemFont() -> Typeface {
        let opticalSize = 1_869_640_570 as CFNumber  // the 'opsz' axis
        func font(at size: CGFloat) -> CTFont {
            let system = CTFontCreateUIFontForLanguage(.system, size, nil)!
            let fixed = CTFontDescriptorCreateCopyWithVariation(
                CTFontCopyFontDescriptor(system), opticalSize, bodySize)
            return CTFontCreateWithFontDescriptor(fixed, size, nil)
        }
        let body = CTFontCreateUIFontForLanguage(.system, bodySize, nil)!
        let design = font(at: designSize)
        // The tracking is what body text has on top of the untracked advances.
        let tracked = width("ll", font: body, kern: 0) * designSize / bodySize
        let tracking = (tracked - width("ll", font: design, kern: 0)) / 2
        return Typeface(font: design, tracking: tracking)
    }

    /// The point size of body text, whose optical size and tracking San Francisco is laid out at.
    private static let bodySize: CGFloat = 17

    private init(font: CTFont, tracking: CGFloat) {
        self.font = font
        self.tracking = tracking
    }

    /// Number of distinct glyph outlines made so far; a glyph is made once,
    /// however often and wherever it is drawn.
    var cachedGlyphCount: Int {
        lock.withLock { glyphs.count }
    }

    /// The width of `text` in `font` at its size, in the units of that size.
    func width(of text: String) -> CGFloat {
        Self.width(text, font: font, kern: tracking)
    }

    private static func width(_ text: String, font: CTFont, kern: CGFloat) -> CGFloat {
        CTLineGetTypographicBounds(line(text, font: font, kern: kern), nil, nil, nil)
    }

    // MARK: Text views

    /// The attributes that set text in a text view in the typeface at `size` points, so that
    /// each line is as wide as `layout(of:)` says, scaled to `size`.
    func textAttributes(size: CGFloat) -> [NSAttributedString.Key: Any] {
        let sized = CTFontCreateCopyWithAttributes(font, size, nil, nil)
        // The platform may track the font by its size on its own: add what is missing.
        let own =
            (Self.width("ll", font: sized, kern: 0) - Self.width("ll", font: font, kern: 0) * size / Self.designSize)
            / 2
        let kern = tracking * size / Self.designSize - own
        // CTFont and the platform's font class are one object (toll-free bridged).
        var attributes: [NSAttributedString.Key: Any] = [.font: unsafeBitCast(sized, to: PlatformFont.self)]
        if abs(kern) > 1e-9 { attributes[.kern] = kern }
        return attributes
    }

    // MARK: Outlines

    /// `text`, a single line, laid out at the design size.
    func layout(of text: String) -> LineLayout {
        let line = ctLine(text)
        var layout = LineLayout(width: Float(CTLineGetTypographicBounds(line, nil, nil, nil)))
        for run in CTLineGetGlyphRuns(line) as! [CTRun] {
            let count = CTRunGetGlyphCount(run)
            guard count > 0 else { continue }
            let attributes = CTRunGetAttributes(run) as NSDictionary
            let runFont = attributes[kCTFontAttributeName] as! CTFont
            var ids = [CGGlyph](repeating: 0, count: count)
            var positions = [CGPoint](repeating: .zero, count: count)
            CTRunGetGlyphs(run, CFRange(location: 0, length: count), &ids)
            CTRunGetPositions(run, CFRange(location: 0, length: count), &positions)
            for (id, position) in zip(ids, positions) {
                let outline = outline(of: id, in: runFont)
                guard !outline.verbs.isEmpty else { continue }
                layout.glyphs.append(.init(outline: outline, x: Float(position.x)))
            }
        }
        return layout
    }

    private func ctLine(_ text: String) -> CTLine { Self.line(text, font: font, kern: tracking) }

    private static func line(_ text: String, font: CTFont, kern: CGFloat) -> CTLine {
        var attributes: [NSAttributedString.Key: Any] = [kCTFontAttributeName as NSAttributedString.Key: font]
        if kern != 0 { attributes[.kern] = kern }
        return CTLineCreateWithAttributedString(NSAttributedString(string: text, attributes: attributes))
    }

    private func outline(of glyph: CGGlyph, in font: CTFont) -> GlyphOutline {
        let key = GlyphKey(font: CTFontCopyPostScriptName(font) as String, glyph: glyph)
        if let cached = lock.withLock({ glyphs[key] }) { return cached }
        let outline = CTFontCreatePathForGlyph(font, glyph, nil).map(Self.outline(of:)) ?? GlyphOutline()
        lock.withLock { glyphs[key] = outline }
        return outline
    }

    /// `path` in the core's path format, flipped to y pointing down.
    private static func outline(of path: CGPath) -> GlyphOutline {
        var outline = GlyphOutline()
        var current = CGPoint.zero
        func add(_ verb: GeometryVerb, _ points: CGPoint...) {
            outline.verbs.append(verb.rawValue)
            for point in points { outline.coords += [Float(point.x), Float(-point.y)] }
        }
        path.applyWithBlock { element in
            let points = element.pointee.points
            switch element.pointee.type {
            case .moveToPoint:
                add(.move, points[0])
                current = points[0]
            case .addLineToPoint:
                add(.line, points[0])
                current = points[0]
            case .addQuadCurveToPoint:
                // TrueType outlines are quadratic; raise them to cubics.
                let (control, end) = (points[0], points[1])
                add(
                    .cubic,
                    CGPoint(
                        x: current.x + 2 / 3 * (control.x - current.x), y: current.y + 2 / 3 * (control.y - current.y)),
                    CGPoint(x: end.x + 2 / 3 * (control.x - end.x), y: end.y + 2 / 3 * (control.y - end.y)), end)
                current = end
            case .addCurveToPoint:
                add(.cubic, points[0], points[1], points[2])
                current = points[2]
            case .closeSubpath:
                break
            @unknown default:
                break
            }
        }
        return outline
    }
}

/// The three typefaces, one per `Font`. The object the core measures with: it picks the
/// typeface by Font.
final class Typefaces: TextMeasurer, @unchecked Sendable {
    private final class BundleToken {}

    /// The bundled typefaces, nil if the app lacks a file.
    static let shared = Typefaces(bundle: Bundle(for: BundleToken.self))

    let handDrawn: Typeface
    let normal = Typeface.systemFont()
    let code: Typeface

    init?(bundle: Bundle) {
        guard let handDrawn = Typeface(url: bundle.url(forResource: "Excalifont-Regular", withExtension: "ttf")),
            let code = Typeface(url: CodeFont.fileURL)
        else { return nil }
        self.handDrawn = handDrawn
        self.code = code
    }

    func typeface(for font: Font) -> Typeface {
        switch font {
        case .handDrawn: handDrawn
        case .normal: normal
        case .code: code
        }
    }

    func lineWidth(text: String, font: Font, fontSize: Double) -> Double {
        typeface(for: font).width(of: text) * fontSize / Typeface.designSize
    }
}

extension Editor {
    /// An editor that measures text with the bundled typefaces (or, should the app lack
    /// one, without a measurer, so that labels keep the lines saved in the file).
    static func withTypefaces() -> Editor {
        let editor = Editor()
        if let typefaces = Typefaces.shared { editor.setTextMeasurer(measurer: typefaces) }
        return editor
    }
}
