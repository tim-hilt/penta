import SwiftUI

/// File › New Filter (⇧⌘N), after New; asks the focused Window's Tasks, and is disabled unless it shows Tasks.
struct FilterCommands: Commands {
    @FocusedValue(\.navigation) private var navigation
    @FocusedValue(\.tasksWindow) private var tasks

    var body: some Commands {
        CommandGroup(after: .newItem) {
            Button("New Filter") { tasks?.newFilter() }
                .keyboardShortcut("n", modifiers: [.shift, .command])
                .disabled(tasks == nil || navigation?.canCreateFilter != true)
        }
    }
}
