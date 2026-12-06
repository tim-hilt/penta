import SwiftUI

extension View {
    /// The quick actions of a Task row: its context menu (long press, right click: the Priority
    /// palette, "Tags…", a divider, then Reject), a trailing swipe that Rejects and, on iPhone and
    /// iPad, a leading swipe that opens the same Tag picker.
    func taskQuickActions(_ task: ListedTask) -> some View {
        modifier(TaskQuickActions(task: task))
    }
}

private struct TaskQuickActions: ViewModifier {
    @Environment(TasksModel.self) private var model
    let task: ListedTask
    @State private var isPickingTags = false

    func body(content: Content) -> some View {
        content
            .swipeActions(edge: .trailing) {
                SwipeAction("Reject", systemImage: "xmark", role: .destructive) { model.close(task, as: .rejected) }
            }
            #if os(iOS)
                .swipeActions(edge: .leading, allowsFullSwipe: true) {
                    SwipeAction("Tags", systemImage: "tag") { isPickingTags = true }
                }
            #endif
            .contextMenu {
                // The palette applies a tap at once and closes the menu (it would stay open);
                // a row that moves does so animated. Menus ignore a symbol's foregroundStyle:
                // `tint` colours the circles.
                Picker(
                    "Priority",
                    selection: Binding(
                        get: { task.priority },
                        set: { priority in withAnimation { model.setPriority(task, to: priority) } })
                ) {
                    ForEach(UInt8(1)...4, id: \.self) { priority in
                        Label {
                            Text(verbatim: "P\(priority)")
                        } icon: {
                            Image(systemName: "circle.fill")
                        }
                        .tint(ListedTask.color(ofPriority: priority))
                        .tag(priority)
                    }
                }
                .pickerStyle(.palette)
                .menuActionDismissBehavior(.enabled)
                Button("Tags…", systemImage: "tag") { isPickingTags = true }
                Divider()
                Button("Reject", systemImage: "xmark.circle", role: .destructive) {
                    model.close(task, as: .rejected)
                }
            }
            .sheet(isPresented: $isPickingTags) {
                TagPicker(selected: (model.task(id: task.id) ?? task).tags.map(\.name)) { tag in
                    isPickingTags = false
                    // A row that leaves the Filter or changes Group does so animated.
                    withAnimation { _ = model.toggleTag(task, tag) }
                }
            }
    }
}
