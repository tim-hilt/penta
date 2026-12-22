import SwiftUI

#if os(macOS)
    import AppKit
#else
    import UIKit
#endif

/// The user's choice of appearance: follow the system, or always Light or
/// always Dark. It sets the appearance of the whole app (window, sheets,
/// Settings), so everything that follows the appearance (Dark mode on the
/// Canvas, chrome colours, thumbnails) follows the choice with no code of its
/// own. Like Dark mode, it never changes a Drawing or an export (ADR-0010).
enum Appearance: String, CaseIterable {
    case system, light, dark

    /// Where it is kept in the settings.
    static let key = "appearance"

    /// The stored choice; System when none (or an unknown one) is stored.
    static func stored(in settings: UserDefaults = .standard) -> Appearance {
        settings.string(forKey: key).flatMap(Appearance.init(rawValue:)) ?? .system
    }

    var title: LocalizedStringResource {
        switch self {
        case .system: "System"
        case .light: "Light"
        case .dark: "Dark"
        }
    }

    #if os(macOS)
        /// For `NSApp.appearance`: nil follows the system.
        var nsAppearance: NSAppearance? {
            switch self {
            case .system: nil
            case .light: NSAppearance(named: .aqua)
            case .dark: NSAppearance(named: .darkAqua)
            }
        }
    #else
        /// For the window's `overrideUserInterfaceStyle`; it reaches the sheets
        /// the window presents.
        var userInterfaceStyle: UIUserInterfaceStyle {
            switch self {
            case .system: .unspecified
            case .light: .light
            case .dark: .dark
            }
        }
    #endif
}

/// The Appearance the Command Menu shows without keeping it, in place of the stored one; none while
/// no Appearance is selected there.
@MainActor @Observable final class AppearancePreview {
    var appearance: Appearance?
}

extension UserDefaults {
    /// Where this Device's look, its Appearance and its Accent Color, is kept: the standard defaults, or a
    /// temporary suite for UI tests and screenshots (`-UITesting…`), so that they neither see nor
    /// change the user's. There `-UITestingAccent=<#rrggbb>` and `-UITestingAppearance=<light|dark>` (used
    /// by `make screenshot`) preset them; not `-accent <#rrggbb>`: on the Mac a value argument keeps the
    /// window from appearing.
    nonisolated(unsafe) static let look: UserDefaults = {
        let arguments = ProcessInfo.processInfo.arguments
        guard arguments.contains(where: { $0.hasPrefix("-UITesting") }) else { return .standard }
        let look = UserDefaults(suiteName: UUID().uuidString)!
        for (flag, key) in [("-UITestingAccent=", AccentColor.key), ("-UITestingAppearance=", Appearance.key)] {
            if let argument = arguments.first(where: { $0.hasPrefix(flag) }) {
                look.set(String(argument.dropFirst(flag.count)), forKey: key)
            }
        }
        return look
    }()
}

/// The Appearance picker, for Settings and the Mac's View menu.
struct AppearancePicker: View {
    @AppStorage(Appearance.key, store: .look) private var appearance = Appearance.system

    var body: some View {
        Picker("Appearance", selection: $appearance) {
            ForEach(Appearance.allCases, id: \.self) { Text($0.title).tag($0) }
        }
        .accessibilityIdentifier("appearance")
    }
}

#if os(macOS)
    /// View > Appearance on the Mac: System, Light or Dark.
    struct AppearanceCommands: Commands {
        var body: some Commands {
            CommandGroup(after: .toolbar) {
                Divider()
                AppearancePicker()
            }
        }
    }
#endif

extension View {
    /// Applies the stored Appearance to the app, now and whenever it changes.
    func appliesAppearance() -> some View { modifier(AppliesAppearance()) }
}

private struct AppliesAppearance: ViewModifier {
    @AppStorage(Appearance.key, store: .look) private var kept = Appearance.system
    @Environment(AppearancePreview.self) private var preview

    func body(content: Content) -> some View {
        let appearance = preview.appearance ?? kept
        #if os(macOS)
            // The app's appearance reaches every window, Settings included.
            content.onChange(of: appearance, initial: true) { NSApp.appearance = appearance.nsAppearance }
        #else
            content.styledWindow { $0.overrideUserInterfaceStyle = appearance.userInterfaceStyle }
        #endif
    }
}

#if !os(macOS)
    extension View {
        /// Runs `style` on the window the view is in, as soon as it is in one and at each update.
        func styledWindow(_ style: @escaping (UIWindow) -> Void) -> some View { background(WindowStyle(style: style)) }
    }

    private struct WindowStyle: UIViewRepresentable {
        let style: (UIWindow) -> Void

        func makeUIView(context: Context) -> StyledView {
            let view = StyledView()
            view.isUserInteractionEnabled = false
            view.style = style
            return view
        }

        func updateUIView(_ view: StyledView, context: Context) { view.style = style }

        final class StyledView: UIView {
            var style: (UIWindow) -> Void = { _ in } {
                didSet { window.map(style) }
            }

            override func didMoveToWindow() {
                super.didMoveToWindow()
                window.map(style)
            }
        }
    }
#endif
