import SwiftUI

/// The one look of every swipe action: the symbol in a circle, red for a destructive one and the
/// accent otherwise, its title beneath.
struct SwipeAction: View {
    @Environment(\.palette) private var palette
    let title: LocalizedStringKey
    let systemImage: String
    var role: ButtonRole?
    let action: () -> Void

    init(_ title: LocalizedStringKey, systemImage: String, role: ButtonRole? = nil, action: @escaping () -> Void) {
        self.title = title
        self.systemImage = systemImage
        self.role = role
        self.action = action
    }

    var body: some View {
        let destructive = role == .destructive
        Button(role: role, action: action) {
            // The colour on the symbol alone: on the whole button it would paint the title, which
            // sits on the page, in the page's colour too.
            Label {
                Text(title)
            } icon: {
                glyph(!destructive && palette.isThemed ? palette.page : .white)
            }
        }
        .tint(destructive ? .red : palette.accent)
        .accessibilityLabel(Text(title))  // outside a `List`, not taken from the Label
    }

    /// A `List` draws a plain symbol white whatever its style; one drawn in its colour keeps it.
    private func glyph(_ color: Color) -> Image {
        #if canImport(UIKit)
            let image = UIImage(systemName: systemImage)?.withTintColor(UIColor(color), renderingMode: .alwaysOriginal)
            return image.map(Image.init(uiImage:)) ?? Image(systemName: systemImage)
        #else
            return Image(systemName: systemImage)
        #endif
    }
}

extension View {
    /// A row offering `SwipeAction`s: tall enough for the title beneath the symbol, which a shorter
    /// row would put beside it.
    func swipeActionRow() -> some View { frame(minHeight: 32) }
}
