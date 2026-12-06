import SwiftUI

/// File › New Filter (⇧⌘N), after New; disabled unless Tasks is the selected Context.
struct FilterCommands: Commands {
    let navigation: AppNavigation
    let tasks: TasksModel

    var body: some Commands {
        CommandGroup(after: .newItem) {
            Button("New Filter", action: tasks.newFilter)
                .keyboardShortcut("n", modifiers: [.shift, .command])
                .disabled(navigation.selected != .tasks || navigation.isItemOpen)
        }
    }
}
