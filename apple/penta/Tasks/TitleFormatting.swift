import SwiftUI

extension AttributedString {
    /// A Title with its Inline formatting and links (the core's `parseTitle`): emphasis, strong and code,
    /// and ligatures (`->` as →) when markers are removed.
    /// Markers are removed, or with `markers: .hidden` kept but made too small to see, so that the
    /// text keeps its length for an editor; `.shown` keeps them as typed, and then the links are plain
    /// text too, so that a tap places the caret. Otherwise `links` says how they are drawn. Code is
    /// matched to `font`, the one the Title is drawn in (`TitleText` passes it).
    init(
        title: String, markers: Markers = .removed, links: Links = .plain,
        font: PlatformFont = .preferredFont(forTextStyle: .body)
    ) {
        self.init(title)
        let parsed = parseTitle(text: title)
        let spans = parsed.inlines
        for span in spans {  // outer spans first, so an inner one adds to what its outer set
            guard let range = Range(span.nsRange, in: self) else { continue }
            if span.kind == .code {
                // Not the `.code` intent, which `Text` draws in the text font. Hack has no bold or
                // italic of its own, so the outer spans' emphasis is drawn by synthesis instead of
                // their intents, which would make `Text` look for a bold or italic Hack.
                for run in self[range].runs {
                    let intent = run.inlinePresentationIntent ?? []
                    self[run.range].inlinePresentationIntent = nil
                    self[run.range].mergeAttributes(
                        CodeFont.swiftUI(
                            for: font, bold: intent.contains(.stronglyEmphasized),
                            italic: intent.contains(.emphasized)))
                }
                continue
            }
            var intent = self[range].inlinePresentationIntent ?? []
            intent.insert(span.kind == .strong ? .stronglyEmphasized : .emphasized)
            self[range].inlinePresentationIntent = intent
        }
        guard markers != .shown else { return }
        for link in parsed.links {
            guard let range = Range(link.textRange, in: self) else { continue }
            guard links == .clickable else { continue }
            self[range].underlineStyle = .single
            self[range].link = URL(string: link.target)
        }
        let ranges = spans.flatMap { [$0.openingMarker, $0.closingMarker] } + parsed.links.flatMap(\.markers)
        // Sequences like `->` become one glyph where the text isn't edited; no marker overlaps one.
        let glyphs = markers == .removed ? ligatures(text: title) : []
        let edits = ranges.map { ($0, String?.none) } + glyphs.map { ($0.nsRange, $0.glyph) }
        // Last first, so that changing one doesn't move the ranges before it.
        for (edit, glyph) in edits.sorted(by: { $0.0.location > $1.0.location }) {
            guard let range = Range(edit, in: self) else { continue }
            if let glyph {
                let attributes = self[range].runs.first?.attributes ?? AttributeContainer()
                replaceSubrange(range, with: AttributedString(glyph, attributes: attributes))
            } else if markers == .removed {
                removeSubrange(range)
            } else {
                self[range].font = .system(size: 0.01)
            }
        }
    }

    enum Markers { case shown, hidden, removed }

    /// How a Title draws its links: `plain` as their text, or `clickable`, underlined and opening the
    /// page, in the text's own colour. Only links a tap opens are underlined.
    enum Links { case plain, clickable }
}

/// A Title drawn with its Inline formatting (`AttributedString(title:)`), its code matched to the
/// font of the environment.
struct TitleText: View {
    let title: String
    var links: AttributedString.Links = .plain
    @Environment(\.font) private var font
    @Environment(\.fontResolutionContext) private var context

    var body: some View {
        CodeFont.text(AttributedString(title: title, links: links, font: resolvedFont(font, in: context)))
            .textRenderer(CodeFont.Renderer())
    }
}

/// `font` (the environment's; nil is `.body`) as the platform font it is drawn in, at the
/// Dynamic Type size of `context`.
func resolvedFont(_ font: SwiftUI.Font?, in context: SwiftUI.Font.Context) -> PlatformFont {
    (font ?? .body).resolve(in: context).ctFont as PlatformFont
}

extension LinkSpan {
    fileprivate var textRange: NSRange { NSRange(location: Int(textStart), length: Int(textEnd - textStart)) }
    /// `[` and `](target)` of `[text](target)`; none for a bare address.
    fileprivate var markers: [NSRange] {
        [
            NSRange(location: Int(start), length: Int(textStart - start)),
            NSRange(location: Int(textEnd), length: Int(end - textEnd)),
        ].filter { $0.length > 0 }
    }
}

extension Ligature {
    fileprivate var nsRange: NSRange { NSRange(location: Int(start), length: Int(end - start)) }
}

extension InlineSpan {
    fileprivate var nsRange: NSRange { NSRange(location: Int(start), length: Int(end - start)) }
    fileprivate var openingMarker: NSRange { NSRange(location: Int(start), length: Int(markerLen)) }
    fileprivate var closingMarker: NSRange { NSRange(location: Int(end - markerLen), length: Int(markerLen)) }
}
