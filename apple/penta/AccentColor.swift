import SwiftUI

/// The user's Accent Color as picked, not the shade a mode shows it in (see `Palette`); stored as
/// `#rrggbb`, as on the web.
struct AccentColor: RawRepresentable, Equatable {
    /// `0xRRGGBB`.
    let rgb: UInt32

    /// Where it is kept in `UserDefaults.look`: per Device, like the Appearance.
    static let key = "accent"

    /// Forest green, until the user picks one. The asset catalog's `AccentColor` has its shades for
    /// what the system draws before the app does.
    static let `default` = AccentColor(rgb: defaultAccent())

    init(rgb: UInt32) { self.rgb = rgb }

    init?(rawValue: String) {
        guard rawValue.count == 7, rawValue.first == "#", rawValue.dropFirst().allSatisfy(\.isHexDigit),
            let rgb = UInt32(rawValue.dropFirst(), radix: 16)
        else { return nil }
        self.rgb = rgb
    }

    var rawValue: String { "#" + String(format: "%06x", rgb) }

    /// A colour from the system's colour picker, brought into sRGB.
    init(_ color: Color, in environment: EnvironmentValues) {
        let resolved = color.resolve(in: environment)
        rgb = [resolved.red, resolved.green, resolved.blue].reduce(0) { rgb, channel in
            rgb << 8 | UInt32((min(max(channel, 0), 1) * 255).rounded())
        }
    }
}

/// The Accent Color in Settings: the system's colour picker, and Reset once one is picked.
struct AccentColorPicker: View {
    @AppStorage(AccentColor.key, store: .look) private var accent = AccentColor.default
    @Environment(\.self) private var environment

    var body: some View {
        ColorPicker("Accent Color", selection: picked, supportsOpacity: false)
            .accessibilityIdentifier("accent-color")
        if accent != .default {
            Button("Reset Accent Color") { accent = .default }
                .accessibilityIdentifier("accent-color-reset")
        }
    }

    private var picked: Binding<Color> {
        Binding(get: { Color(hex: accent.rawValue) }, set: { accent = AccentColor($0, in: environment) })
    }
}

extension View {
    /// Shows the app in the stored Accent Color, now and whenever it changes.
    func appliesAccentColor() -> some View { modifier(AppliesAccentColor()) }
}

private struct AppliesAccentColor: ViewModifier {
    @AppStorage(AccentColor.key, store: .look) private var accent = AccentColor.default

    func body(content: Content) -> some View {
        let palette = Palette(accent)
        content.palette(palette)
            #if os(iOS)
                // What UIKit draws: the iPhone's tab bar, alerts, text carets.
                .styledWindow { $0.tintColor = UIColor(palette.accent) }
            #endif
    }
}
