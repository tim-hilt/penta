import SwiftUI

/// One of the app's five Contexts, in the fixed order of the tabs (named so
/// that it does not shadow SwiftUI's `Context`).
enum AppContext: String, CaseIterable, Identifiable {
    case tasks, notes, drawings, bookmarks, books

    var id: String { rawValue }

    var title: LocalizedStringResource {
        switch self {
        case .tasks: "Tasks"
        case .notes: "Notes"
        case .drawings: "Drawings"
        case .bookmarks: "Bookmarks"
        case .books: "Books"
        }
    }

    var symbol: String {
        switch self {
        case .tasks: "checklist"
        case .notes: "note.text"
        case .drawings: "scribble.variable"
        case .bookmarks: "bookmark"
        case .books: "books.vertical"
        }
    }

    /// The name beside the symbol, as in the tab bar, the sidebar and the placeholder.
    var label: some View {
        Label {
            Text(title)
        } icon: {
            Image(systemName: symbol)
        }
    }

    #if os(iOS)
        /// `label` with its symbol drawn in `color`, if any: the tab bar of iOS 26 draws unselected
        /// symbols in its own colour, whatever the tint or appearance asks for.
        @ViewBuilder func label(color: UIColor?) -> some View {
            if let color, let icon = Self.tabIcon("\(symbol).fill", color) ?? Self.tabIcon(symbol, color) {
                Label {
                    Text(title)
                } icon: {
                    Image(uiImage: icon)
                }
            } else {
                label
            }
        }

        /// The symbol in `color`, as a bitmap: the tab bar redraws a symbol image its own way.
        private static func tabIcon(_ name: String, _ color: UIColor) -> UIImage? {
            let size = UIImage.SymbolConfiguration(pointSize: 22)
            guard let symbol = UIImage(systemName: name, withConfiguration: size)?.withTintColor(color) else {
                return nil
            }
            return UIGraphicsImageRenderer(size: symbol.size).image { _ in symbol.draw(at: .zero) }
                .withRenderingMode(.alwaysOriginal)
        }
    #endif

    /// The digit that, with ⌘, switches to the Context: 1 for the first.
    var shortcutDigit: Int { Self.allCases.firstIndex(of: self)! + 1 }
}
