import SwiftUI

/// The Theme section of Settings: one Preview card per Theme, Excalidraw first. A card shows the
/// Theme's background with its name in its text colour, in the variant in effect (Light or Dark),
/// so it flips with the Appearance. Choosing a card applies the Theme at once; the chosen one is
/// marked.
struct ThemeCards: View {
    @AppStorage(Theme.key) private var chosen = ""
    @Environment(\.colorScheme) private var colorScheme
    @Environment(\.palette) private var palette

    var body: some View {
        LazyVGrid(columns: [GridItem(.adaptive(minimum: 96), spacing: 12)], spacing: 12) {
            ForEach(Theme.provided) { theme in card(theme) }
        }
        .padding(.vertical, 4)
    }

    private func card(_ theme: Theme) -> some View {
        let variant = colorScheme == .dark ? theme.dark : theme.light
        let isChosen = Theme.named(chosen) == theme
        return Button {
            chosen = theme.id
        } label: {
            Text(theme.name)
                .foregroundStyle(Color(hex: variant.text))
                .frame(maxWidth: .infinity, minHeight: 56)
                .background(Color(hex: variant.background), in: .rect(cornerRadius: 10))
                .overlay {
                    RoundedRectangle(cornerRadius: 10)
                        .strokeBorder(
                            isChosen ? palette.accent : Color.primary.opacity(0.2), lineWidth: isChosen ? 3 : 1)
                }
        }
        .buttonStyle(.plain)
        .accessibilityIdentifier("theme-\(theme.id)")
        .accessibilityAddTraits(isChosen ? .isSelected : [])
    }
}

extension Color {
    /// `0xRRGGBB`, the same in both modes.
    fileprivate init(hex: UInt32) {
        self.init(
            red: Double(hex >> 16 & 0xFF) / 255, green: Double(hex >> 8 & 0xFF) / 255, blue: Double(hex & 0xFF) / 255)
    }
}
