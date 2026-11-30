import SwiftUI

/// The Theme section of Settings: one Preview card per Theme, Excalidraw first, then the Custom
/// ones and a "+" card. A card shows the Theme's background with its name in its text colour, in
/// the variant in effect (Light or Dark), so it flips with the Appearance. Choosing a card applies
/// the Theme at once; the chosen one is marked. A card's menu offers Duplicate, and for a Custom
/// Theme Edit and Delete; "+" copies the chosen Theme. All open the editor.
struct ThemeCards: View {
    @AppStorage(Theme.key, store: .look) private var chosen = ""
    @Environment(\.colorScheme) private var colorScheme
    @Environment(\.palette) private var palette
    @Environment(ThemeStore.self) private var themes
    /// The Theme in the editor: a draft or a Custom Theme.
    @State private var editing: Theme?

    var body: some View {
        LazyVGrid(columns: [GridItem(.adaptive(minimum: 96), spacing: 12)], spacing: 12) {
            ForEach(themes.all) { theme in card(theme) }
            addCard
        }
        .padding(.vertical, 4)
        .sheet(item: $editing) { theme in
            ThemeEditor(theme: theme, themes: themes) { saved in
                if let saved { chosen = saved.id }
            }
            .id(theme.id)  // a new editor, not the last one's state
            .themed()
        }
    }

    private func card(_ theme: Theme) -> some View {
        let isChosen = (themes.find(chosen) ?? .excalidraw) == theme
        let isCustom = themes.custom.contains(theme)
        return Button {
            chosen = theme.id
        } label: {
            face(Text(theme.name), theme: theme, isChosen: isChosen)
        }
        .buttonStyle(.plain)
        .accessibilityIdentifier("theme-\(theme.id)")
        .accessibilityAddTraits(isChosen ? .isSelected : [])
        // A Menu, not a context menu: inside a Form row, which this grid is, only the first
        // context menu of the row opens.
        .overlay(alignment: .topTrailing) {
            Menu {
                if isCustom { Button("Edit") { editing = theme }.accessibilityIdentifier("theme-edit") }
                Button("Duplicate") { editing = themes.draft(copying: theme) }
                    .accessibilityIdentifier("theme-duplicate")
                if isCustom {
                    Button("Delete", role: .destructive) { themes.remove(theme.id) }
                        .accessibilityIdentifier("theme-delete")
                }
            } label: {
                Image(systemName: "ellipsis.circle").padding(6)
                    .foregroundStyle(Color(hex: (colorScheme == .dark ? theme.dark : theme.light).text))
            }
            .menuStyle(.button).buttonStyle(.plain).menuIndicator(.hidden)
            .accessibilityLabel("\(theme.name) options")
        }
    }

    private var addCard: some View {
        Button {
            editing = themes.draft(copying: themes.find(chosen) ?? .excalidraw)
        } label: {
            face(Image(systemName: "plus"), theme: nil, isChosen: false)
        }
        .buttonStyle(.plain)
        .accessibilityLabel("New Theme")
        .accessibilityIdentifier("theme-add")
    }

    /// The card's look: `theme`'s colours in the variant in effect, or the chrome's own for none.
    private func face(_ content: some View, theme: Theme?, isChosen: Bool) -> some View {
        let variant = theme.map { colorScheme == .dark ? $0.dark : $0.light }
        return
            content
            .foregroundStyle(variant.map { Color(hex: $0.text) } ?? palette.text)
            .frame(maxWidth: .infinity, minHeight: 56)
            .background(variant.map { Color(hex: $0.background) } ?? palette.island, in: .rect(cornerRadius: 10))
            .overlay {
                RoundedRectangle(cornerRadius: 10)
                    .strokeBorder(isChosen ? palette.accent : Color.primary.opacity(0.2), lineWidth: isChosen ? 3 : 1)
            }
    }
}

extension Color {
    /// `0xRRGGBB`, the same in both modes.
    init(hex: UInt32) {
        self.init(
            red: Double(hex >> 16 & 0xFF) / 255, green: Double(hex >> 8 & 0xFF) / 255, blue: Double(hex & 0xFF) / 255)
    }

    /// The colour as `0xRRGGBB` in sRGB, as the colour pickers hand it over.
    func hex(in environment: EnvironmentValues) -> UInt32 {
        let resolved = resolve(in: environment)
        return [resolved.red, resolved.green, resolved.blue].reduce(0) { rgb, channel in
            rgb << 8 | UInt32((min(max(channel, 0), 1) * 255).rounded())
        }
    }
}
