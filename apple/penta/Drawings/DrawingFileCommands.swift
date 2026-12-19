import SwiftUI

extension FocusedValues {
    /// Shows the file picker of the Drawings Gallery; nil while that is not in front.
    @Entry var pickDrawingFile: Binding<DrawingsWindow.FilePick?>?
}

/// File > Open… (⌘O) and Import…, for the Drawings Gallery. (The Books
/// Gallery has its own Import… on the same shortcut; one is enabled at a time.)
struct DrawingFileCommands: Commands {
    @FocusedBinding(\.pickDrawingFile) private var pick

    var body: some Commands {
        CommandGroup(after: .newItem) {
            Button("Open…") { pick = .open }
                .keyboardShortcut("o", modifiers: .command)
                .disabled(pick == nil)
            Button("Import Drawing…") { pick = .importCopy }
                .disabled(pick == nil)
        }
    }
}
