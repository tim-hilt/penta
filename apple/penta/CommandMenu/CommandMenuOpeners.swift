import SwiftUI

/// The "Search or run… ⌘K" field at the top of the Contexts sidebar: looks like a search field,
/// and a click or tap opens the Command Menu, as ⌘K does. Takes `navigation` as a parameter: UIKit
/// lays out an iPad's sidebar header outside the SwiftUI environment, and a lookup there crashes.
struct CommandMenuField: View {
    let navigation: AppNavigation

    var body: some View {
        Button {
            navigation.isShowingCommandMenu = true
        } label: {
            HStack(spacing: 6) {
                Image(systemName: "magnifyingglass")
                Text("Search or run…")
                Spacer(minLength: 0)
                Text("⌘K")
            }
            .foregroundStyle(.secondary)
            .padding(.horizontal, 10)
            .padding(.vertical, 7)
            .background(.quaternary, in: .rect(cornerRadius: 8))
            .contentShape(.rect)
        }
        .buttonStyle(.plain)
        .accessibilityLabel("Search or run…")
        .accessibilityIdentifier("command-menu-open")
    }
}

extension View {
    /// ⌘F opens the Command Menu, which replaced the Search of a list. In a Context's list only:
    /// the Reader keeps its own find.
    func findOpensCommandMenu() -> some View {
        modifier(FindOpensCommandMenu())
    }
}

private struct FindOpensCommandMenu: ViewModifier {
    @Environment(AppNavigation.self) private var navigation

    func body(content: Content) -> some View {
        content.background {
            Button("Find") { navigation.isShowingCommandMenu = true }
                .keyboardShortcut("f")
                .opacity(0)
                .accessibilityHidden(true)
        }
    }
}
