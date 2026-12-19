import SwiftUI

/// The Go menu: ⌘1–⌘5 switch Contexts, except while an Item is open; with a
/// Book open, Back (a Jump) and the Table of Contents.
struct GoCommands: Commands {
    @FocusedValue(\.navigation) private var navigation
    #if os(macOS)
        @FocusedValue(\.reader) private var reader
        @FocusedValue(\.showTableOfContents) private var showTableOfContents
        @FocusedValue(\.backTarget) private var backTarget
    #endif

    var body: some Commands {
        CommandMenu("Go") {
            Button("Command Menu") { navigation?.isShowingCommandMenu.toggle() }
                .disabled(navigation == nil)
                .keyboardShortcut("k")
            // In the menu, not on a button of its view: a text field takes the key before that.
            Button("Add Text as Task") { navigation?.addTypedTextAsTask() }
                .keyboardShortcut(.return, modifiers: .command)
                .disabled(navigation?.isShowingCommandMenu != true)
            Divider()
            ForEach(AppContext.allCases) { context in
                Button(String(localized: context.title)) { navigation?.selected = context }
                    .keyboardShortcut(KeyEquivalent(Character("\(context.shortcutDigit)")))
                    .disabled(navigation?.canSwitchContext != true)
            }
            #if os(macOS)
                if reader != nil {
                    Divider()
                    Button(backTarget.map { "Back to \($0.name)" } ?? "Back") { reader?.view?.goBack() }
                        .disabled(backTarget == nil)
                    Button("Table of Contents") { showTableOfContents?.wrappedValue = true }
                        .keyboardShortcut("t", modifiers: [.option, .command])
                        .disabled(showTableOfContents == nil)
                }
            #endif
        }
    }
}
