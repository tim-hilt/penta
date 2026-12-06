import SwiftUI

/// Edits a copy of a Theme: its name and four colours with the system colour picker (no opacity),
/// both variants previewed side by side. Every change shows in the whole app at once; Done saves
/// and hands over what was stored, Cancel hands over nothing and leaves everything as it was. No
/// contrast figures are shown: the user judges.
struct ThemeEditor: View {
    let themes: ThemeStore
    let initialName: String
    /// Called when the editor closes, with the saved Theme on Done.
    let onClose: (Theme?) -> Void

    @State private var draft: Theme
    @Environment(\.dismiss) private var dismiss
    @Environment(\.self) private var environment

    init(theme: Theme, themes: ThemeStore, onClose: @escaping (Theme?) -> Void) {
        (self.themes, initialName, self.onClose) = (themes, theme.name, onClose)
        _draft = State(initialValue: theme)
    }

    var body: some View {
        NavigationStack {
            Form {
                Section {
                    TextField("Name", text: $draft.name).accessibilityIdentifier("theme-name")
                        .themedRows()
                }
                Section {
                    HStack(spacing: 12) {
                        preview(draft.light)
                        preview(draft.dark)
                    }
                    .themedRows()
                }
                Section("Light") {
                    picker("Background", \.light.background)
                    picker("Text", \.light.text)
                }
                .themedRows()
                Section("Dark") {
                    picker("Background", \.dark.background)
                    picker("Text", \.dark.text)
                }
                .themedRows()
            }
            .formStyle(.grouped)
            .navigationTitle("Theme")
            #if os(iOS)
                .navigationBarTitleDisplayMode(.inline)
            #endif
            .toolbar {
                ToolbarItem(placement: .cancellationAction) {
                    Button("Cancel") { close(nil) }.accessibilityIdentifier("theme-cancel")
                }
                ToolbarItem(placement: .confirmationAction) {
                    Button("Done") { close(done()) }.accessibilityIdentifier("theme-done")
                }
            }
        }
        #if os(macOS)
            .frame(width: 380, height: 460)
        #endif
        .interactiveDismissDisabled()
        .onAppear { themes.preview = draft }
        .onChange(of: draft) { _, draft in themes.preview = draft }
        // Also when it closes otherwise, as with the Mac's Settings window.
        .onDisappear { themes.preview = nil }
    }

    private func preview(_ variant: Variant) -> some View {
        Text(isBlank(draft.name) ? "Name" : draft.name)
            .foregroundStyle(Color(hex: variant.text))
            .frame(maxWidth: .infinity, minHeight: 64)
            .background(Color(hex: variant.background), in: .rect(cornerRadius: 10))
            .overlay { RoundedRectangle(cornerRadius: 10).strokeBorder(Color.primary.opacity(0.2)) }
    }

    private func picker(_ title: LocalizedStringKey, _ colour: WritableKeyPath<Theme, UInt32>) -> some View {
        ColorPicker(
            title,
            selection: Binding(
                get: { Color(hex: draft[keyPath: colour]) },
                set: { draft[keyPath: colour] = $0.hex(in: environment) }),
            supportsOpacity: false)
    }

    /// The result: a blank name becomes the one the editor opened with.
    private func done() -> Theme {
        var result = draft
        if isBlank(result.name) { result.name = initialName }
        return themes.save(result)
    }

    private func isBlank(_ name: String) -> Bool { name.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty }

    private func close(_ saved: Theme?) {
        themes.preview = nil
        onClose(saved)
        dismiss()
    }
}
