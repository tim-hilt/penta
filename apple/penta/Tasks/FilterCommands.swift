import SwiftUI

/// File › New Filter (⇧⌘N), after New; disabled unless the focused Window shows Tasks.
struct FilterCommands: Commands {
    @FocusedValue(\.navigation) private var navigation
    let tasks: TasksModel

    var body: some Commands {
        CommandGroup(after: .newItem) {
            Button("New Filter", action: tasks.newFilter)
                .keyboardShortcut("n", modifiers: [.shift, .command])
                .disabled(navigation?.canCreateFilter != true)
        }
    }
}
