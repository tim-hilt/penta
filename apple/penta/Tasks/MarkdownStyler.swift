import SwiftUI

#if canImport(UIKit)
    import UIKit
#else
    import AppKit
#endif

extension NSAttributedString.Key {
    /// What to draw in place of the characters it covers, when it is as long as they are: a bullet
    /// for `-`, the number a list has reached, a glyph for a ligature like `->`. The text itself stays as typed.
    static let markerDisplay = NSAttributedString.Key("penta.markerDisplay")
    /// The `NSTextAttachment` to draw in place of the character it covers, the first of an Image's
    /// line, whose other characters are hidden. The text itself stays as typed.
    static let imageDisplay = NSAttributedString.Key("penta.imageDisplay")
}

/// Live Preview: styles a Description from the core's parse. Every line is rendered but the raw
/// range of the caret, where the markers show.
enum MarkdownStyler {
    static var baseFont: PlatformFont { .preferredFont(forTextStyle: .body) }

    static func baseAttributes(_ colors: TextColors = .system) -> [NSAttributedString.Key: Any] {
        [.font: baseFont, .foregroundColor: colors.text]
    }

    /// Replaces the attributes of `text` with its styling for a caret at `caret` (UTF-16); without
    /// one, as while the text isn't being edited, every line is rendered. An Image shows, once
    /// rendered, as what `images` draws for it. Colours come from `colors`.
    static func style(
        _ text: NSMutableAttributedString, caret: Int?, images: ImageAttachments? = nil,
        colors: TextColors = .system
    ) {
        style(text, raw: raw(of: text.string, caret: caret), images: images, colors: colors)
    }

    /// The range of `text` that shows raw for a caret at `caret` (UTF-16); none without one.
    static func raw(of text: String, caret: Int?) -> NSRange? {
        caret.map { rawRange(text: text, caret: UInt32(clamping: $0)) }.map { NSRange($0.start, $0.end) }
    }

    /// Styles `text` with the range `raw` raw, see `style(_:caret:images:)`.
    static func style(
        _ text: NSMutableAttributedString, raw: NSRange?, images: ImageAttachments?, colors: TextColors = .system
    ) {
        let source = text.string
        let all = NSRange(location: 0, length: text.length)
        text.beginEditing()
        defer { text.endEditing() }
        text.setAttributes(baseAttributes(colors), range: all)
        let caretLine = raw ?? NSRange(location: NSNotFound, length: 0)
        let description = parseDescription(text: source)

        func isRaw(_ range: NSRange) -> Bool {
            caretLine.location <= range.location && range.upperBound <= caretLine.upperBound
        }
        func fade(_ range: NSRange, hidden: Bool) {
            guard range.length > 0 else { return }
            if hidden {
                text.addAttributes(
                    [.font: PlatformFont.systemFont(ofSize: 0.01), .foregroundColor: PlatformColor.clear], range: range)
            } else {
                text.addAttribute(.foregroundColor, value: colors.secondary, range: range)
            }
        }

        /// Hides `line` but for its first character, which draws `attachment`.
        func show(_ attachment: NSTextAttachment, on line: NSRange, label: String) {
            fade(line, hidden: true)
            text.addAttribute(.imageDisplay, value: attachment, range: NSRange(location: line.location, length: 1))
            #if canImport(UIKit)
                text.addAttribute(.accessibilityTextCustom, value: label, range: line)
            #endif
        }

        for block in description.blocks {
            let line = NSRange(block.start, block.end)
            let marker = NSRange(block.markerStart, block.markerEnd)
            let hidden = !isRaw(line)
            switch block.kind {
            case .paragraph:
                break
            case .image:
                guard hidden, line.length > 0, let attachment = images?.attachment(for: block.target) else { break }
                show(attachment, on: line, label: String(localized: "Image"))
            case .video:
                guard hidden, line.length > 0, let attachment = images?.video(for: block.target) else { break }
                show(attachment, on: line, label: String(localized: "Video"))
            case .heading:
                text.addAttribute(.font, value: headingFont(level: Int(block.level)), range: line)
                #if canImport(UIKit)
                    text.addAttribute(.accessibilityTextHeadingLevel, value: Int(block.level), range: line)
                #endif
                fade(marker, hidden: hidden)
            case .quote:
                let style = NSMutableParagraphStyle()
                style.firstLineHeadIndent = 12
                style.headIndent = 12
                text.addAttributes(
                    [.paragraphStyle: style, .foregroundColor: colors.secondary], range: line)
                fade(marker, hidden: hidden)
            case .bullet, .numbered:
                text.addAttribute(.foregroundColor, value: colors.secondary, range: marker)
                // Only the marker's own characters, not the space after it.
                let characters = NSRange(marker.location, marker.upperBound - 1)
                let symbol = block.kind == .bullet ? "•" : "\(block.number)."
                let shown = hidden && symbol.utf16.count == characters.length
                if shown { text.addAttribute(.markerDisplay, value: symbol, range: characters) }
                // Wrapped lines start where the item's text does.
                let prefix = NSMutableString(
                    string: (source as NSString).substring(with: NSRange(line.location, marker.upperBound)))
                if shown {
                    let at = NSRange(location: characters.location - line.location, length: characters.length)
                    prefix.replaceCharacters(in: at, with: symbol)
                }
                let style = NSMutableParagraphStyle()
                style.headIndent = prefix.size(withAttributes: [.font: baseFont]).width
                text.addAttribute(.paragraphStyle, value: style, range: line)
            case .codeFence:
                text.addAttributes(
                    [
                        .font: monospaced(baseFont), .backgroundColor: colors.fence,
                    ], range: line)
                // Each fence line's marker holds its line break, so hiding it hides the line.
                fade(marker, hidden: hidden)
                fade(NSRange(block.closingStart, block.closingEnd), hidden: hidden)
            }
        }

        for span in description.inlines {
            let range = NSRange(span.start, span.end)
            switch span.kind {
            case .emphasis: transformFont(of: text, in: range) { $0.adding(.italic) }
            case .strong: transformFont(of: text, in: range) { $0.adding(.bold) }
            case .code:
                transformFont(of: text, in: range) { monospaced($0) }
                text.addAttribute(.backgroundColor, value: colors.fence, range: range)
            }
            let markers = [
                NSRange(location: range.location, length: Int(span.markerLen)),
                NSRange(location: range.upperBound - Int(span.markerLen), length: Int(span.markerLen)),
            ]
            for marker in markers { fade(marker, hidden: !isRaw(range)) }
        }

        for link in description.links {
            let range = NSRange(link.start, link.end)
            let rendered = !isRaw(range)
            fade(NSRange(link.start, link.textStart), hidden: rendered)
            fade(NSRange(link.textEnd, link.end), hidden: rendered)
            // Raw, it is plain text: a tap puts the caret in it instead of opening it.
            guard rendered, let url = URL(string: link.target) else { continue }
            linked(text, url, range: NSRange(link.textStart, link.textEnd))
        }

        for ligature in ligatures(text: source) {
            let range = NSRange(ligature.start, ligature.end)
            guard !isRaw(range) else { continue }
            // As long as the sequence, so that carets and ranges keep their meaning: the glyph, then
            // word joiners, which draw nothing.
            let padding = String(repeating: "\u{2060}", count: range.length - ligature.glyph.utf16.count)
            text.addAttribute(.markerDisplay, value: ligature.glyph + padding, range: range)
        }
    }

    /// Draws `range` of `text` as a link to `url`: the line's own colour, underlined, never the tint
    /// (see `linkAppearance`).
    static func linked(_ text: NSMutableAttributedString, _ url: URL, range: NSRange) {
        text.addAttributes([.link: url, .underlineStyle: NSUnderlineStyle.single.rawValue], range: range)
    }

    /// The text views' link-text attributes: no colour, so that a link keeps the colour its line has
    /// rather than the tint; on the Mac the pointing hand, which replacing AppKit's default would lose.
    static var linkAppearance: [NSAttributedString.Key: Any] {
        #if canImport(UIKit)
            [:]
        #else
            [.cursor: NSCursor.pointingHand]
        #endif
    }

    private static func headingFont(level: Int) -> PlatformFont {
        let scale: CGFloat = [1: 1.5, 2: 1.3, 3: 1.15][level] ?? 1
        return PlatformFont.systemFont(ofSize: baseFont.pointSize * scale, weight: .bold)
    }

    private static func monospaced(_ font: PlatformFont) -> PlatformFont {
        let mono = PlatformFont.monospacedSystemFont(ofSize: font.pointSize, weight: .regular)
        return mono.adding(traits: font.traits)
    }

    /// Outer spans come first, so an inner one adds to what its outer set.
    private static func transformFont(
        of text: NSMutableAttributedString, in range: NSRange, _ change: (PlatformFont) -> PlatformFont
    ) {
        text.enumerateAttribute(.font, in: range) { value, run, _ in
            text.addAttribute(.font, value: change((value as? PlatformFont) ?? baseFont), range: run)
        }
    }
}

/// Live Preview of a text being edited: styles it again only when the text or the raw range of its
/// caret changed since it last did, so that a caret moving within its line, or an edit reported
/// twice (as a change and as a selection), costs no styling of the whole text.
struct LivePreview {
    private var styled: (text: String, raw: NSRange?, colors: TextColors)?

    /// Styles `text` as `MarkdownStyler.style` does, unless it is styled so already. Returns whether it styled.
    @discardableResult
    mutating func style(
        _ text: NSMutableAttributedString, caret: Int?, images: ImageAttachments?, colors: TextColors = .system
    ) -> Bool {
        let source = text.string
        let raw = MarkdownStyler.raw(of: source, caret: caret)
        if let styled, styled.raw == raw, styled.text == source, styled.colors == colors { return false }
        MarkdownStyler.style(text, raw: raw, images: images, colors: colors)
        styled = (source, raw, colors)
        return true
    }
}

extension NSRange {
    init<T: BinaryInteger>(_ start: T, _ end: T) {
        self.init(location: Int(start), length: Int(end - start))
    }
}

/// Draws what `markerDisplay` and `imageDisplay` ask for in place of the text, which stays as typed.
final class MarkerDisplay: NSObject, NSTextContentStorageDelegate {
    func textContentStorage(_ storage: NSTextContentStorage, textParagraphWith range: NSRange) -> NSTextParagraph? {
        guard let source = storage.textStorage else { return nil }
        let paragraph = NSMutableAttributedString(attributedString: source.attributedSubstring(from: range))
        var changed = false
        let all = NSRange(location: 0, length: paragraph.length)
        paragraph.enumerateAttribute(.markerDisplay, in: all) { value, run, _ in
            guard let shown = value as? String, shown.utf16.count == run.length else { return }
            paragraph.replaceCharacters(in: run, with: shown)
            changed = true
        }
        paragraph.enumerateAttribute(.imageDisplay, in: all) { value, run, _ in
            guard let attachment = value as? NSTextAttachment else { return }
            paragraph.replaceCharacters(in: run, with: NSAttributedString(attachment: attachment))
            changed = true
        }
        return changed ? NSTextParagraph(attributedString: paragraph) : nil
    }
}

extension PlatformColor {
    #if !canImport(UIKit)
        static var label: NSColor { .labelColor }
        static var secondaryLabel: NSColor { .secondaryLabelColor }
    #endif

    static var fenceTint: PlatformColor {
        #if canImport(UIKit)
            .secondarySystemFill
        #else
            .quaternarySystemFill
        #endif
    }
}

extension PlatformFont {
    enum Trait { case bold, italic }

    #if canImport(UIKit)
        typealias Traits = UIFontDescriptor.SymbolicTraits
    #else
        typealias Traits = NSFontDescriptor.SymbolicTraits
    #endif

    #if canImport(UIKit)
        private static let (boldTrait, italicTrait): (Traits, Traits) = (.traitBold, .traitItalic)
    #else
        private static let (boldTrait, italicTrait): (Traits, Traits) = (.bold, .italic)
    #endif

    var traits: Traits { fontDescriptor.symbolicTraits.intersection([Self.boldTrait, Self.italicTrait]) }

    func adding(_ trait: Trait) -> PlatformFont { adding(traits: trait == .bold ? Self.boldTrait : Self.italicTrait) }

    func adding(traits added: Traits) -> PlatformFont {
        let all = fontDescriptor.symbolicTraits.union(added)
        #if canImport(UIKit)
            return fontDescriptor.withSymbolicTraits(all).map { PlatformFont(descriptor: $0, size: pointSize) } ?? self
        #else
            return PlatformFont(descriptor: fontDescriptor.withSymbolicTraits(all), size: pointSize) ?? self
        #endif
    }
}
