import SwiftUI

#if canImport(UIKit)
    import UIKit
#else
    import AppKit
#endif

/// The chrome's colours under a Theme, each following Light and Dark mode on its own, so a change of
/// appearance needs no code. Views read it from the environment (`\.palette`); the app sets it from
/// the chosen Theme (`appliesTheme`).
///
/// Excalidraw keeps its hand-picked values (light ones, and from its dark theme, `theme.scss`, the
/// ones for Dark mode), the system's page and its own accent: the `AccentColor` colour set in
/// Assets.xcassets, registered as the global accent in project.yml. Every other Theme derives them
/// from its two colours (ADR-0038).
struct Palette {
    /// Whether a Theme other than Excalidraw is in effect, which paints page, text and accent itself.
    let isThemed: Bool
    /// The page, text, secondary text (markers, quotes) and accent of a themed app.
    let page, text, secondary, accent: Color
    /// Island and sheet surface: `--island-bg-color`.
    let island: Color
    /// Grey control group fill: `--color-surface-low`.
    let controlFill: Color
    /// Checked tool fill: `--color-surface-primary-container`.
    let checkedFill: Color
    /// Checked tool glyph: `--color-on-primary-container`.
    let checkedGlyph: Color
    /// Divider between tool groups.
    let divider: Color
    /// Colour picker panel: `--color-surface-mid`.
    let pickerPanel: Color
    /// Text field fill and border: `--input-bg-color`, `--input-border-color`.
    let inputFill, inputBorder: Color
    /// Selected panel option: Excalidraw's accent (`--color-primary-light`).
    let optionSelected: Color
    /// Checkerboard behind transparent swatches.
    let checkerboard: Color
    /// What the Live Preview editor and the Article reader draw their text with.
    let textColors: TextColors

    init(_ theme: Theme) {
        isThemed = theme != .excalidraw
        let tokens = isThemed ? Tokens(derivedFrom: theme) : .excalidraw
        page = tokens.page.color
        text = tokens.text.color
        secondary = tokens.secondary.color
        accent = tokens.accent.map(\.color) ?? .accentColor
        island = tokens.island.color
        controlFill = tokens.controlFill.color
        checkedFill = tokens.checkedFill.color
        checkedGlyph = tokens.checkedGlyph.color
        divider = tokens.divider.color
        pickerPanel = tokens.pickerPanel.color
        inputFill = tokens.inputFill.color
        inputBorder = tokens.inputBorder.color
        optionSelected = tokens.optionSelected.color
        checkerboard = tokens.checkerboard.color
        textColors =
            isThemed
            ? TextColors(
                text: tokens.text.platform, secondary: tokens.secondary.platform, fence: tokens.controlFill.platform,
                theme: theme) : .system
    }
}

/// The colours of text in the Live Preview editor and the Article reader: text, secondary (markers,
/// quotes) and the fill behind code. Equal when they come from the same Theme, so that a view can
/// tell whether a restyle is due.
struct TextColors: Equatable {
    let text, secondary, fence: PlatformColor
    let theme: Theme

    /// The system's, under Excalidraw.
    static let system = TextColors(
        text: .label, secondary: .secondaryLabel, fence: .fenceTint, theme: .excalidraw)

    static func == (a: Self, b: Self) -> Bool { a.theme == b.theme }
}

extension EnvironmentValues {
    /// The chrome's colours; Excalidraw's until the app sets the chosen Theme's.
    @Entry var palette = Palette(.excalidraw)
}

extension View {
    /// Applies the chosen Theme to the app, now and whenever it changes: the palette in the
    /// environment, and everything `themed()` does.
    func appliesTheme() -> some View { modifier(AppliesTheme()) }

    /// Paints the view's surface, text and accent in the palette of the environment, if a Theme
    /// other than Excalidraw is in effect, lists and forms included; Excalidraw leaves the system's
    /// look. The root has it by `appliesTheme()`; a sheet, which has no background of the root's,
    /// asks for it itself.
    func themed() -> some View { modifier(Themed()) }

    /// The rows of a list or form on the Theme's island surface, if a Theme other than Excalidraw
    /// is in effect.
    func themedRows() -> some View { modifier(ThemedRows()) }
}

private struct AppliesTheme: ViewModifier {
    @AppStorage(Theme.key, store: .look) private var id = ""
    @Environment(ThemeStore.self) private var themes

    func body(content: Content) -> some View {
        let palette = Palette(themes.applied(id))
        #if os(iOS)
            // In the body, not `onChange`: the proxies reach only views created after them, and the
            // tab bar is made with the first frame.
            SystemChrome.apply(palette)
        #endif
        return content.themed().environment(\.palette, palette)
    }
}

extension View {
    /// A swipe action in the accent: the glyph in the page's colour, as `themed()`'s text colour
    /// would make it the accent's own.
    func accentSwipeAction() -> some View { modifier(AccentSwipeAction()) }
}

private struct AccentSwipeAction: ViewModifier {
    @Environment(\.palette) private var palette

    func body(content: Content) -> some View {
        content.tint(palette.accent).foregroundStyle(palette.isThemed ? palette.page : .white)
    }
}

private struct ThemedRows: ViewModifier {
    @Environment(\.palette) private var palette

    func body(content: Content) -> some View {
        content.listRowBackground(palette.isThemed ? palette.island : nil)
    }
}

private struct Themed: ViewModifier {
    @Environment(\.palette) private var palette

    func body(content: Content) -> some View {
        content
            .tint(palette.isThemed ? palette.accent : nil)
            .foregroundStyle(palette.isThemed ? AnyShapeStyle(palette.text) : AnyShapeStyle(.primary))
            .scrollContentBackground(palette.isThemed ? .hidden : .automatic)
            .background { if palette.isThemed { palette.page.ignoresSafeArea() } }
            #if os(iOS)
                .containerBackground(for: .navigation) { if palette.isThemed { palette.page } }
            #endif
    }
}

/// One colour in the two modes, as `0xRRGGBB`.
private struct Swatch {
    var light: UInt32
    var dark: UInt32

    init(_ light: UInt32, _ dark: UInt32) { (self.light, self.dark) = (light, dark) }

    /// The steps of both variants through `step`.
    init(of theme: Theme, _ step: (Variant) -> UInt32) { self.init(step(theme.light), step(theme.dark)) }

    var color: Color { Color(platform) }

    /// The colour that follows Light and Dark mode, for text views.
    var platform: PlatformColor {
        #if canImport(UIKit)
            UIColor { $0.userInterfaceStyle == .dark ? UIColor(hex: dark) : UIColor(hex: light) }
        #else
            NSColor(name: nil) {
                $0.bestMatch(from: [.darkAqua, .aqua]) == .darkAqua ? NSColor(hex: dark) : NSColor(hex: light)
            }
        #endif
    }
}

/// Every colour of a `Palette` as `Swatch`es.
private struct Tokens {
    var page, text, secondary: Swatch
    /// Nil keeps the system's accent.
    var accent: Swatch?
    var island, controlFill, checkedFill, checkedGlyph, divider, pickerPanel, inputFill, inputBorder,
        optionSelected, checkerboard: Swatch

    static let excalidraw = Tokens(
        page: Swatch(0xFFFFFF, 0x121212), text: Swatch(0x1B1B1F, 0xE3E3E8), secondary: Swatch(0x1B1B1F, 0xE3E3E8),
        accent: nil,
        island: Swatch(0xFFFFFF, 0x232329), controlFill: Swatch(0xECECF4, 0x232329),
        checkedFill: Swatch(0xE0DFFF, 0x403E6A), checkedGlyph: Swatch(0x030064, 0xE0DFFF),
        divider: Swatch(0xF1F0FF, 0x46464F), pickerPanel: Swatch(0xF7F7F7, 0x18181B),
        inputFill: Swatch(0xFFFFFF, 0x121212), inputBorder: Swatch(0xEBEBEB, 0x2E2E2E),
        optionSelected: Swatch(0xE3E2FE, 0x4F4D6F), checkerboard: Swatch(0xFFFFFF, 0x232329))

    /// As the web's `chromeColors` derives them: text is the accent, the background is on it.
    init(derivedFrom theme: Theme) {
        func step(_ step: @escaping (Steps) -> UInt32) -> Swatch { Swatch(of: theme) { step($0.steps) } }
        page = step(\.page)
        text = Swatch(of: theme, \.text)
        secondary = step(\.secondary)
        accent = text
        island = step(\.island)
        controlFill = step(\.control)
        checkedFill = step(\.checked)
        checkedGlyph = text
        divider = step(\.divider)
        pickerPanel = step(\.control)
        inputFill = step(\.page)
        inputBorder = step(\.divider)
        optionSelected = step(\.checked)
        checkerboard = step(\.island)
    }

    private init(
        page: Swatch, text: Swatch, secondary: Swatch, accent: Swatch?, island: Swatch, controlFill: Swatch,
        checkedFill: Swatch, checkedGlyph: Swatch, divider: Swatch, pickerPanel: Swatch, inputFill: Swatch,
        inputBorder: Swatch, optionSelected: Swatch, checkerboard: Swatch
    ) {
        (self.page, self.text, self.secondary, self.accent) = (page, text, secondary, accent)
        (self.island, self.controlFill, self.checkedFill, self.checkedGlyph) = (
            island, controlFill, checkedFill, checkedGlyph
        )
        (self.divider, self.pickerPanel, self.inputFill, self.inputBorder) = (
            divider, pickerPanel, inputFill, inputBorder
        )
        (self.optionSelected, self.checkerboard) = (optionSelected, checkerboard)
    }
}

extension PlatformColor {
    fileprivate convenience init(hex: UInt32) {
        self.init(
            red: CGFloat(hex >> 16 & 0xFF) / 255, green: CGFloat(hex >> 8 & 0xFF) / 255,
            blue: CGFloat(hex & 0xFF) / 255, alpha: 1)
    }
}

#if os(iOS)
    /// What SwiftUI can't colour: large and inline titles and the segmented control's
    /// labels. Set on UIKit's appearance proxies, which reach only views created afterwards.
    @MainActor enum SystemChrome {
        static func apply(_ palette: Palette) {
            let text: UIColor? = palette.isThemed ? palette.textColors.text : nil
            let titles: [NSAttributedString.Key: Any] = text.map { [.foregroundColor: $0] } ?? [:]

            let bar = UINavigationBarAppearance()
            bar.configureWithDefaultBackground()
            bar.titleTextAttributes = titles
            bar.largeTitleTextAttributes = titles
            let proxy = UINavigationBar.appearance()
            proxy.standardAppearance = bar
            proxy.scrollEdgeAppearance = bar
            proxy.compactAppearance = bar

            UISegmentedControl.appearance().setTitleTextAttributes(titles, for: .normal)
            UISegmentedControl.appearance().setTitleTextAttributes(titles, for: .selected)
        }
    }
#endif
