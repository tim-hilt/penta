import SwiftUI

#if canImport(UIKit)
    import UIKit
#else
    import AppKit
#endif

/// Code set in Hack next to a text font, wherever the app shows code (ADR-0028).
///
/// Hack's size is worked out from the x-heights of the two fonts, so that lowercase letters are as
/// tall as the text's, and follows the text font's size, and so Dynamic Type. Only Hack Regular is
/// bundled: bold and italic are synthesised, as text attributes (stroke and obliqueness) for
/// attributed strings and as a `Font` for SwiftUI. Characters Hack lacks come from the system's fonts.
struct CodeFont {
    /// Hack at the matched size, regular.
    let font: PlatformFont
    /// Whether the text font is bold, and so the code is drawn so.
    let isBold: Bool
    /// Whether the text font is italic, and so the code is drawn so.
    let isItalic: Bool

    /// The code font for `text`.
    init(for text: PlatformFont) {
        let traits = text.traits
        isBold = traits.contains(PlatformFont.boldTrait)
        isItalic = traits.contains(PlatformFont.italicTrait)
        font = Self.hack(size: text.pointSize * Self.scale(for: text))
    }

    /// The attributes that draw code in place of the text font's: the font, and bold and italic as
    /// stroke and slant.
    var attributes: [NSAttributedString.Key: Any] {
        var attributes: [NSAttributedString.Key: Any] = [.font: font]
        if isBold { attributes[.strokeWidth] = -Self.boldStroke }
        if isItalic { attributes[.obliqueness] = Self.slant }
        return attributes
    }

    /// The attributes that draw code in SwiftUI text, which follows Dynamic Type (relative to `.body`).
    /// `bold` and `italic` are the emphasis of the spans around the code, which a Title keeps only in
    /// its runs, not in a font.
    func swiftUI(bold: Bool, italic: Bool) -> AttributeContainer {
        var container = AttributeContainer()
        let regular = SwiftUI.Font.custom(
            Self.name, size: Self.bodySize * Self.scale(for: .bodyAtDefaultSize), relativeTo: .body)
        container.font = bold ? regular.bold() : regular
        if italic {
            #if canImport(UIKit)
                container.uiKit.obliqueness = Self.slant
            #else
                container.appKit.obliqueness = Self.slant
            #endif
        }
        return container
    }

    /// Hack's size per point of `text`'s, from the two x-heights: about 0.95 next to San Francisco.
    static func scale(for text: PlatformFont) -> CGFloat {
        text.xHeight / hack(size: text.pointSize).xHeight
    }

    private static let name = "Hack-Regular"
    /// Stroke, in percent of the size, that thickens regular letters to look bold, and the slant.
    private static let boldStroke: CGFloat = 3
    private static let slant: CGFloat = 0.2

    /// The size of `.body` at the default Dynamic Type setting, which `Font.custom(relativeTo:)` scales from.
    private static var bodySize: CGFloat { PlatformFont.bodyAtDefaultSize.pointSize }

    private final class BundleToken {}

    /// The bundled Hack Regular file; nil only in a broken build.
    static let fileURL = Bundle(for: BundleToken.self).url(forResource: name, withExtension: "ttf")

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

extension PlatformFont {
    /// `.body` at the default Dynamic Type setting.
    fileprivate static var bodyAtDefaultSize: PlatformFont {
        #if canImport(UIKit)
            preferredFont(
                forTextStyle: .body,
                compatibleWith: UITraitCollection(preferredContentSizeCategory: .large))
        #else
            preferredFont(forTextStyle: .body)
        #endif
    }
}
