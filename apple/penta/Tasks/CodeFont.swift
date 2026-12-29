import SwiftUI

#if canImport(UIKit)
    import UIKit
#else
    import AppKit
#endif

/// Code set in Hack next to a text font, wherever the app shows code (ADR-0028).
///
/// Hack's size is worked out from the x-heights of the two fonts, so that lowercase letters are as
/// tall as the text's (about 95 % of its size next to San Francisco), and so follows the text font's
/// size and Dynamic Type. Only Hack Regular is bundled: code next to bold or italic text is
/// synthesised bold and slanted. Characters Hack lacks come from the system's fonts.
enum CodeFont {
    /// Hack, regular, at the size matching `text`.
    static func font(for text: PlatformFont) -> PlatformFont {
        hack(size: text.pointSize * text.xHeight / hack(size: text.pointSize).xHeight)
    }

    /// The attributes that draw code in place of `text` in an attributed string: the font, and
    /// bold and italic as stroke and slant.
    static func attributes(for text: PlatformFont) -> [NSAttributedString.Key: Any] {
        var attributes: [NSAttributedString.Key: Any] = [.font: font(for: text)]
        let traits = text.traits
        if traits.contains(PlatformFont.boldTrait) { attributes[.strokeWidth] = -boldStroke }
        if traits.contains(PlatformFont.italicTrait) { attributes[.obliqueness] = slant }
        return attributes
    }

    /// The attributes that draw code in place of `text` in SwiftUI text, which draws neither stroke
    /// nor obliqueness, nor a bold or italic of a family without them: they are drawn by `Renderer`,
    /// for `Text` that `text(_:)` made. `bold` and `italic` add the emphasis of the spans around the
    /// code, which a Title keeps in its runs, not in a font.
    static func swiftUI(for text: PlatformFont, bold: Bool, italic: Bool) -> AttributeContainer {
        let traits = text.traits
        let hack = font(for: text)
        var container = AttributeContainer()
        container.font = SwiftUI.Font(hack)
        let synthesis = Synthesis(
            stroke: bold || traits.contains(PlatformFont.boldTrait) ? hack.pointSize * boldStroke / 100 : 0,
            slant: italic || traits.contains(PlatformFont.italicTrait) ? slant : 0)
        if synthesis != Synthesis() { container[SynthesisKey.self] = synthesis }
        return container
    }

    /// `string` as a `Text` whose code `Renderer` draws bold and italic as `swiftUI` asked.
    static func text(_ string: AttributedString) -> Text {
        guard string.runs.contains(where: { $0[SynthesisKey.self] != nil }) else { return Text(string) }
        return string.runs.reduce(Text(verbatim: "")) { text, run in
            let part = Text(AttributedString(string[run.range]))
            guard let synthesis = run[SynthesisKey.self] else { return Text("\(text)\(part)") }
            return Text("\(text)\(part.customAttribute(synthesis))")
        }
    }

    /// Draws the code of `text(_:)` bold, by drawing it again shifted by its stroke, and italic, by
    /// slanting it about its baseline.
    struct Renderer: TextRenderer {
        func draw(layout: Text.Layout, in context: inout GraphicsContext) {
            for line in layout {
                for run in line {
                    guard let synthesis = run[Synthesis.self] else {
                        context.draw(run)
                        continue
                    }
                    var slanted = context
                    let baseline = run.typographicBounds.origin.y
                    slanted.concatenate(
                        CGAffineTransform(a: 1, b: 0, c: -synthesis.slant, d: 1, tx: synthesis.slant * baseline, ty: 0))
                    for step in 0...(synthesis.stroke > 0 ? 2 : 0) {
                        var shifted = slanted
                        shifted.translateBy(x: synthesis.stroke * CGFloat(step) / 2, y: 0)
                        shifted.draw(run)
                    }
                }
            }
        }
    }

    /// Bold and italic drawn for code: the `stroke`, in points, it is thickened by, and the `slant`
    /// (horizontal shift per unit of height); 0 for none.
    private struct Synthesis: TextAttribute {
        var stroke: CGFloat = 0
        var slant: CGFloat = 0
    }

    private enum SynthesisKey: AttributedStringKey {
        typealias Value = Synthesis
        static let name = "penta.codeSynthesis"
    }

    /// The bundled Hack Regular file; nil only in a broken build.
    static let fileURL = Bundle(for: BundleToken.self).url(forResource: name, withExtension: "ttf")

    private static let name = "Hack-Regular"
    /// Stroke, in percent of the size, that thickens regular letters to look bold, and the slant.
    private static let boldStroke: CGFloat = 3
    private static let slant: CGFloat = 0.2

    private final class BundleToken {}

    /// Hack is registered with the process on first use; without the file, the system's monospaced font.
    private static let registered: Bool = {
        guard let url = fileURL else { return false }
        return CTFontManagerRegisterFontsForURL(url as CFURL, .process, nil)
    }()

    private static func hack(size: CGFloat) -> PlatformFont {
        if registered, let font = PlatformFont(name: name, size: size) { return font }
        return .monospacedSystemFont(ofSize: size, weight: .regular)
    }
}
