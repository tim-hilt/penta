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
            Label {
                Text(title)
            } icon: {
                glyph
            }
        }
        .tint(destructive ? .red : palette.accent)
        .accessibilityLabel(Text(title))  // outside a `List`, not taken from the Label
    }

    /// White, also outside a `List`, which draws a plain symbol white itself.
    private var glyph: Image {
        #if canImport(UIKit)
            let image = UIImage(systemName: systemImage)?.withTintColor(.white, renderingMode: .alwaysOriginal)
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
