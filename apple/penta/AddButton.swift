import SwiftUI

/// The floating "+" button's geometry (iOS with the tab bar on top), for views that sit beside it.
enum AddButtonMetrics {
    static let size: CGFloat = 56
    static let margin: CGFloat = 12
}

private struct AddButtonExpandedKey: EnvironmentKey { static let defaultValue = false }

extension EnvironmentValues {
    /// Whether the "+" sits in its own row right above the tab bar, not beside the minimised one.
    var addButtonIsExpanded: Bool {
        get { self[AddButtonExpandedKey.self] }
        set { self[AddButtonExpandedKey.self] = newValue }
    }
}

/// A screen's "+": what it says and does.
struct AddButton: Equatable {
    let title: LocalizedStringKey
    let identifier: String
    let action: () -> Void

    /// By what it shows only: an action can't be compared, and a screen's "+" keeps its
    /// action, as that reads the screen's state only when it runs.
    static func == (a: Self, b: Self) -> Bool { a.title == b.title && a.identifier == b.identifier }
}

/// The "+" of each Context's screen in front, for whoever shows it (the tab bar's accessory),
/// wherever the screens are hosted. The screens of a Context form a stack, a pushed one over its
/// first; the last to report wins.
@MainActor @Observable final class AddButtons {
    private struct Screen {
        let id: UUID
        var button: AddButton?
    }

    private var screens: [AppContext: [Screen]] = [:]

    /// Whether the accessory showing the "+" is expanded, above the tab bar, not inline beside the minimised one.
    var isExpanded = false

    /// The "+" of `context`'s front screen; none if that has none or is covered.
    func button(for context: AppContext) -> AddButton? {
        screens[context]?.last?.button
    }

    /// `screen` has appeared, in front of its Context's other screens, with `button` (none while covered).
    func report(_ button: AddButton?, from screen: UUID, in context: AppContext) {
        withdraw(screen, from: context)
        screens[context, default: []].append(Screen(id: screen, button: button))
    }

    /// `screen`'s "+" is now `button`; the screen keeps its place. Nothing for a screen not shown, as
    /// one with a screen pushed over it.
    func update(_ button: AddButton?, from screen: UUID, in context: AppContext) {
        guard let index = screens[context]?.firstIndex(where: { $0.id == screen }) else { return }
        screens[context]?[index].button = button
    }

    /// `screen` is gone or covered by a pushed one; the one below shows again.
    func withdraw(_ screen: UUID, from context: AppContext) {
        screens[context]?.removeAll { $0.id == screen }
    }
}

private struct AddButtonContextKey: EnvironmentKey { static let defaultValue: AppContext? = nil }

extension EnvironmentValues {
    /// The Context the screen belongs to, whose "+" it reports to `AddButtons`.
    var addButtonContext: AppContext? {
        get { self[AddButtonContextKey.self] }
        set { self[AddButtonContextKey.self] = newValue }
    }
}

extension View {
    /// A screen's "+" action, also on the "n" key, where the thumb or pointer expects it:
    /// - iOS with a bottom tab bar (compact width): the tab bar's bottom accessory, set by
    ///   `addButtonAccessory(_:)` (on an iPhone by `ContextTabs`). It sits above the tab bar and, while
    ///   that is minimised, beside it at the same height.
    /// - iOS with the tab bar on top: a floating Liquid Glass button in the lower right, as a
    ///   bottom inset so that the scrolling content clears it.
    /// - Mac: a toolbar button.
    ///
    /// While `isCovered` by a sheet it is gone, so that it does not shine through.
    func addButton(
        _ title: LocalizedStringKey, identifier: String, isCovered: Bool = false, action: @escaping () -> Void
    ) -> some View {
        #if os(iOS)
            modifier(
                AddButtonPlacement(
                    button: isCovered ? nil : AddButton(title: title, identifier: identifier, action: action)))
        #else
            toolbar {
                ToolbarItem {
                    Button(title, systemImage: "plus", action: action)
                        .keyboardShortcut("n", modifiers: [])
                        .accessibilityIdentifier(identifier)
                }
            }
        #endif
    }
}

#if os(iOS)
    extension View {
        /// Shows, on a `TabView` with a bottom tab bar, the `addButton` of the selected Context's
        /// screen in front, which the screens report to `buttons`.
        func addButtonAccessory(_ buttons: AddButtons) -> some View {
            modifier(AddButtonAccessory(buttons: buttons))
        }

        /// Gives the screens in this view `addButtonIsExpanded` as `buttons` know it; for views the
        /// accessory's `TabView` doesn't contain.
        func addButtonPlacement(from buttons: AddButtons) -> some View {
            modifier(PlacementFromButtons(buttons: buttons))
        }
    }

    /// Reports `button` to the bottom tab bar's `AddButtons`, or floats it where the tab bar is on top.
    private struct AddButtonPlacement: ViewModifier {
        let button: AddButton?
        @Environment(\.horizontalSizeClass) private var sizeClass
        @Environment(\.addButtonContext) private var context
        @Environment(AddButtons.self) private var buttons
        /// This screen's identity among its Context's: a screen pushed over it and the other tabs
        /// stay in the hierarchy, but disappear.
        @State private var screen = UUID()

        func body(content: Content) -> some View {
            if sizeClass == .compact {
                content
                    .onAppear { if let context { buttons.report(button, from: screen, in: context) } }
                    .onChange(of: button) { if let context { buttons.update(button, from: screen, in: context) } }
                    .onDisappear { if let context { buttons.withdraw(screen, from: context) } }
            } else {
                content.safeAreaInset(edge: .bottom, alignment: .trailing, spacing: 0) {
                    if let button {
                        Button(action: button.action) {
                            Image(systemName: "plus")
                                .font(.title2.weight(.semibold))
                                .frame(width: AddButtonMetrics.size, height: AddButtonMetrics.size)
                        }
                        .buttonStyle(.glassProminent)
                        .buttonBorderShape(.circle)
                        .tint(.accentColor)
                        .keyboardShortcut("n", modifiers: [])
                        .padding(AddButtonMetrics.margin)
                        .accessibilityLabel(button.title)
                        .accessibilityIdentifier(button.identifier)
                    }
                }
            }
        }
    }

    /// The tab bar's bottom accessory: the "+" of the selected Context's screen in front, gone without one.
    private struct AddButtonAccessory: ViewModifier {
        let buttons: AddButtons
        @Environment(AppNavigation.self) private var navigation

        private var button: AddButton? { buttons.button(for: navigation.selected) }

        func body(content: Content) -> some View {
            content
                .environment(buttons)
                .addButtonPlacement(from: buttons)
                .tabViewBottomAccessory(isEnabled: button != nil) {
                    if let button { AccessoryButton(button: button).reportsPlacement(to: buttons) }
                }
        }
    }

    private struct PlacementFromButtons: ViewModifier {
        let buttons: AddButtons

        func body(content: Content) -> some View {
            content.environment(\.addButtonIsExpanded, buttons.isExpanded)
        }
    }

    /// The accessory's "+".
    struct AccessoryButton: View {
        let button: AddButton

        var body: some View {
            Button(button.title, systemImage: "plus", action: button.action)
                .fontWeight(.semibold)
                .frame(maxWidth: .infinity, maxHeight: .infinity)
                .contentShape(Rectangle())
                .keyboardShortcut("n", modifiers: [])
                .accessibilityIdentifier(button.identifier)
        }
    }

    extension View {
        /// Tells `buttons` whether the `TabView`'s accessory this is in is expanded.
        fileprivate func reportsPlacement(to buttons: AddButtons) -> some View {
            modifier(ReportsPlacement(buttons: buttons))
        }
    }

    private struct ReportsPlacement: ViewModifier {
        let buttons: AddButtons
        @Environment(\.tabViewBottomAccessoryPlacement) private var placement

        func body(content: Content) -> some View {
            content.onChange(of: placement, initial: true) { buttons.isExpanded = placement == .expanded }
        }
    }
#endif
