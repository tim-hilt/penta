import SwiftUI

/// The Tasks Context: the Filters and the Tasks they match, as Todoist-style rows. The Filters
/// list is its home; a Filter opens on top of it.
struct TasksView: View {
    @Environment(TasksModel.self) private var model
    @Environment(TasksWindow.self) private var window

    var body: some View {
        // In the Tasks tab's stack, rooted here at the Filters list, with a Filter pushed on it
        // (its path is `window.openFilterPath`).
        FiltersList()
            .addButton(
                "New Filter", identifier: "add-filter",
                isCovered: window.filterRequest != nil || window.isShowingSheet,
                action: window.newFilter
            )
            .navigationTitle(model.title(of: .filters))
            #if os(iOS)
                .toolbar { SettingsToolbarItem() }
            #endif
            .navigationDestination(for: String.self) { FilterView(id: $0) }
            .taskSheets(isInFront: window.openFilterPath.isEmpty)
    }
}

/// The Tasks the Filter `id` matches, with its Sort menu and a "+" for a new Task.
struct FilterView: View {
    @Environment(TasksModel.self) private var model
    @Environment(TasksWindow.self) private var window
    let id: String

    var body: some View {
        TaskListView(emptyText: "No Open Tasks match.")
            .pullDownOpensCommandMenu()
            .addButton(
                "New Task", identifier: "add-task",
                isCovered: window.filterRequest != nil || window.isShowingSheet
            ) { window.isAddingTask = true }
            .navigationTitle(model.title(of: .filter(id)))
            .toolbar { ToolbarItem { SortMenu() } }
            #if os(iOS)
                .navigationBarTitleDisplayMode(.inline)
            #endif
            .taskSheets(isInFront: true)
            .themed()
    }
}

/// The Tasks of the list shown (`window.tasks`) as rows with their actions, and the toast of the
/// pending Closes; a Task Closed or Reverted animates out or in. A row dragged onto another of its
/// Group becomes its Subtask, between two it moves there, and below the rows or on a heading to the
/// end of its Group (`RowDrop`).
/// Not a `List`: there, a drag only reorders and never reaches a row's drop target.
private struct TaskListView: View {
    @Environment(TasksModel.self) private var model
    @Environment(TasksWindow.self) private var window
    let emptyText: LocalizedStringKey
    /// The row being dragged, from its lift until it is dropped.
    @State private var dragged: GroupRow?
    /// The row the dragged one hovers over, and where on it.
    @State private var mark: RowMark?
    /// The visible height, which the space below the rows fills.
    @State private var viewportHeight: CGFloat = 0
    #if os(iOS)
        @Environment(\.horizontalSizeClass) private var sizeClass
        /// The rows' leading and trailing margin, wider on a wide screen as in a `List`.
        private var margin: CGFloat { sizeClass == .regular ? 20 : 16 }
    #else
        private let margin: CGFloat = 8
    #endif

    var body: some View {
        Group {
            if window.tasks.isEmpty && !window.isGrouped {  // a Group's heading shows even when empty
                ContentUnavailableView {
                    AppContext.tasks.label
                } description: {
                    Text(emptyText)
                }
            } else {
                ScrollView {
                    VStack(spacing: 0) {
                        LazyVStack(alignment: .leading, spacing: 0) {
                            ForEach(window.groups, id: \.tag) { group in
                                if let tag = group.tag {
                                    GroupHeading(tag: tag, margin: margin)
                                        .onDrop(of: [.text], delegate: endDrop)
                                }
                                ForEach(group.tasks) { task in
                                    row(task, in: group.tag)
                                        .id(GroupRow(id: task.id, tag: group.tag))
                                }
                            }
                        }
                        .swipeActionsContainerIfAvailable()
                        Color.clear
                            .frame(maxWidth: .infinity, minHeight: 88, maxHeight: .infinity)
                            .contentShape(Rectangle())
                            .onDrop(of: [.text], delegate: endDrop)
                    }
                    .frame(minHeight: viewportHeight, alignment: .top)
                }
                .onScrollGeometryChange(for: CGFloat.self) {
                    $0.containerSize.height
                } action: {
                    viewportHeight = $1
                }
            }
        }
        .safeAreaInset(edge: .bottom) {
            // While the edit sheet is open, its own toast shows instead.
            if !model.pendingCloses.isEmpty, window.editing.isEmpty {
                ClosedToast(closings: model.pendingCloses)
            }
        }
        .animation(.default, value: model.pendingCloses)
    }

    private func row(_ task: ListedTask, in tag: String?) -> some View {
        let row = GroupRow(id: task.id, tag: tag)
        return TaskListRow(task: task, margin: margin, mark: mark?.row == row ? mark?.zone : nil) {
            dragged = row
        } dropDelegate: { height in
            RowDropDelegate(row: row, height: height, dragged: $dragged, mark: $mark, drop: perform)
        }
    }

    /// The space below the rows and the headings: the end of the dragged row's Group.
    private var endDrop: RowDropDelegate {
        RowDropDelegate(row: nil, height: 0, dragged: $dragged, mark: $mark, drop: perform)
    }

    private func perform(_ dragged: GroupRow, on row: String?, at zone: DropZone) {
        withAnimation { window.drop(dragged.id, on: row, at: zone, in: dragged.tag) }
    }
}

/// A row of a Group: its Task and the Group's Tag (none: the Tasks without a Group). A Task in
/// several Groups has a row in each.
private struct GroupRow: Hashable {
    let id: String
    let tag: String?
}

/// The layout `List` gave the rows and headings.
private enum RowMetrics {
    #if os(macOS)
        static let vertical: CGFloat = 4
        static let minHeight: CGFloat = 0
        static let headingFont = Font.subheadline.bold()
        static let headingStyle = HierarchicalShapeStyle.secondary
        static let headingHeight: CGFloat = 21
        static let headingBottom: CGFloat = 8
        /// Whether a separator runs to the trailing edge, or stops at the margin.
        static let separatorReachesEdge = true
    #else
        static let vertical: CGFloat = 15
        static let minHeight: CGFloat = 44
        static let headingFont = Font.headline
        static let headingStyle = HierarchicalShapeStyle.tertiary
        static let headingHeight: CGFloat = 52
        static let headingBottom: CGFloat = 10
        static let separatorReachesEdge = false
    #endif
}

/// Where on which row a dragged row would land.
private struct RowMark: Equatable {
    let row: GroupRow
    let zone: DropZone
}

/// The heading of a Group: its Tag, in its Tag Color.
private struct GroupHeading: View {
    @Environment(TasksModel.self) private var model
    let tag: String
    let margin: CGFloat

    var body: some View {
        Text(tag)
            .font(RowMetrics.headingFont)
            .foregroundStyle(model.tagEntry(tag).style(default: RowMetrics.headingStyle))
            .accessibilityIdentifier("group-\(tag)")
            .frame(maxWidth: .infinity, minHeight: RowMetrics.headingHeight, alignment: .bottomLeading)
            .padding(.horizontal, margin)
            .padding(.bottom, RowMetrics.headingBottom)
            .contentShape(Rectangle())
    }
}

/// One row of the list: the Task, a separator below it from its Title on, and while a row is
/// dragged over it the mark of where it would land.
private struct TaskListRow: View {
    @Environment(TasksModel.self) private var model
    @Environment(TasksWindow.self) private var window
    @Environment(\.links) private var links
    let task: ListedTask
    let margin: CGFloat
    let mark: DropZone?
    /// The row is lifted for dragging.
    let onLift: () -> Void
    /// The row's drop target, for its height.
    let dropDelegate: (CGFloat) -> RowDropDelegate
    @State private var height: CGFloat = 0

    var body: some View {
        TaskRow(task: task, onCircle: { model.close(task, as: .done) })
            .padding(.vertical, RowMetrics.vertical)
            .padding(.horizontal, margin)
            .frame(minHeight: RowMetrics.minHeight)
            .overlayPreferenceValue(TitleLeading.self) { anchor in
                GeometryReader { proxy in
                    Divider()
                        .padding(.leading, anchor.map { proxy[$0].x } ?? margin)
                        .padding(.trailing, RowMetrics.separatorReachesEdge ? 0 : margin)
                        .frame(maxHeight: .infinity, alignment: .bottom)
                }
            }
            .overlay { DropMark(zone: mark) }
            .contentShape(Rectangle())
            .onTapGesture { links.open(.tasks, id: task.id) { window.startEditing(task) } }
            .onDrag {
                onLift()
                return NSItemProvider(object: task.id as NSString)
            }
            .taskQuickActions(task)
            .onGeometryChange(for: CGFloat.self) {
                $0.size.height
            } action: {
                height = $0
            }
            .onDrop(of: [.text], delegate: dropDelegate(height))
            .accessibilityElement(children: .contain)
            .accessibilityIdentifier("task-row")
    }
}

/// Where a dragged row would land on the row under it: an accent line above or below it, or an
/// accent outline around it for a drop onto it.
private struct DropMark: View {
    let zone: DropZone?

    var body: some View {
        switch zone {
        case .before: line.frame(maxHeight: .infinity, alignment: .top)
        case .after: line.frame(maxHeight: .infinity, alignment: .bottom)
        case .onto:
            RoundedRectangle(cornerRadius: 8)
                .strokeBorder(Color.accentColor, lineWidth: 2)
                .background(Color.accentColor.opacity(0.1), in: .rect(cornerRadius: 8))
                .padding(.horizontal, 4)
        case nil: EmptyView()
        }
    }

    private var line: some View { Color.accentColor.frame(height: 2) }
}

/// Takes the dragged row's drops on one row (`row`, `height` high) or, `row` nil, on the space
/// below the rows. Only drops from a row of the same Group are taken, never on the dragged row.
private struct RowDropDelegate: DropDelegate {
    let row: GroupRow?
    let height: CGFloat
    @Binding var dragged: GroupRow?
    @Binding var mark: RowMark?
    let drop: (_ dragged: GroupRow, _ row: String?, _ zone: DropZone) -> Void

    func validateDrop(info: DropInfo) -> Bool {
        guard let dragged else { return false }
        guard let row else { return true }
        return dragged != row && dragged.tag == row.tag
    }

    func dropUpdated(info: DropInfo) -> DropProposal? {
        if let row {
            let zone = DropZone(y: info.location.y, height: height)
            let new = RowMark(row: row, zone: zone)
            if mark != new { mark = new }
        } else if mark != nil {
            mark = nil
        }
        return DropProposal(operation: .move)
    }

    func dropExited(info: DropInfo) {
        if let row, mark?.row == row { mark = nil }
    }

    func performDrop(info: DropInfo) -> Bool {
        guard let dragged, validateDrop(info: info) else { return false }
        let zone = DropZone(y: info.location.y, height: height)
        (self.dragged, mark) = (nil, nil)
        drop(dragged, row?.id, zone)
        return true
    }
}

extension View {
    /// Lets the rows' swipe actions work outside a `List`, where the system can.
    @ViewBuilder fileprivate func swipeActionsContainerIfAvailable() -> some View {
        if #available(iOS 27, macOS 27, *) { swipeActionsContainer() } else { self }
    }
}

/// The Filter's Sort: a Picker of the Sort keys, and a Direction section while the key has one.
private struct SortMenu: View {
    @Environment(TasksWindow.self) private var window

    var body: some View {
        if let sort = window.sort {
            Menu {
                Picker(
                    "Sort",
                    selection: Binding(
                        get: { sortKey(sort: sort) }, set: { window.setSort(sortWithKey(sort: sort, key: $0)) })
                ) {
                    ForEach(sortKeys(), id: \.self) { key in
                        switch key {
                        case .manual: Text("Manual").tag(key)
                        case .priority: Text("Priority").tag(key)
                        case .due: Text("Due date").tag(key)
                        }
                    }
                }
                if let direction = sort.direction {
                    Section("Direction") {
                        Picker(
                            "Direction",
                            selection: Binding(get: { direction }, set: { window.setSort(sort.with(direction: $0)) })
                        ) {
                            Text("Ascending").tag(Direction.ascending)
                            Text("Descending").tag(Direction.descending)
                        }
                    }
                }
            } label: {
                Label("Sort", systemImage: "arrow.up.arrow.down")
            }
            .accessibilityIdentifier("sort-menu")
        }
    }
}

/// Tells which Tasks were just Closed and offers to Revert them all.
struct ClosedToast: View {
    @Environment(TasksModel.self) private var model
    @Environment(\.addButtonIsExpanded) private var addButtonIsExpanded
    let closings: [Closing]

    var body: some View {
        HStack {
            switch closings {
            case [.done]: Text("Task Done")
            case [.rejected]: Text("Task Rejected")
            default: Text("\(closings.count) Tasks Closed")
            }
            Spacer()
            Button("Revert") { model.revert() }
                .accessibilityIdentifier("revert-close")
        }
        .padding(.horizontal)
        .frame(minHeight: AddButtonMetrics.size)
        .glassEffect(.regular, in: .rect(cornerRadius: 12))
        .padding(.horizontal)
        .padding(.bottom, addButtonIsExpanded ? 12 : 2)  // ~20pt to the "+" or tab bar in both
        .transition(.move(edge: .bottom).combined(with: .opacity))
    }
}

/// A symbol and a text, close together and secondary grey, for the line of Tags.
private func marker(_ text: Text, symbol: String) -> some View {
    HStack(spacing: 3) {
        Image(systemName: symbol).imageScale(.small)
        text
    }
    .foregroundStyle(.secondary)
}

/// One Task: a circle, coloured by Priority, that marks it Done, and beside
/// it the Title, the Description faded on one line, and the Tags fainter still, with the Due date
/// right-aligned on the Tags' line.
/// A Parent shows how many of its Subtasks are Done, a Subtask its Parent's Title, before
/// the Tags. A Blocked Task has a lock at the end. `onCircle` is a tap on the circle.
struct TaskRow: View {
    let task: ListedTask
    /// Whether the Parent's Title is shown as a marker; not where the Parent is already in view.
    var showsParent = true
    let onCircle: () -> Void

    var body: some View {
        HStack(spacing: 12) {
            Button(action: onCircle) {
                Image(systemName: "circle")
                    .font(.title2)
                    .foregroundStyle(task.priorityColor)
            }
            .buttonStyle(.plain)
            .accessibilityLabel("Done")
            VStack(alignment: .leading, spacing: 2) {
                Text(AttributedString(title: task.title, links: .clickable))
                    .tint(.primary)
                    .anchorPreference(key: TitleLeading.self, value: .leading) { $0 }
                let preview = rowPreview(text: task.description)
                if !preview.isEmpty {
                    Text(AttributedString(title: preview, links: .plain))
                        .font(.subheadline)
                        .foregroundStyle(.secondary)
                        .lineLimit(1)
                        .truncationMode(.tail)
                }
                if task.hasMarkers(showsParent: showsParent) || !task.tags.isEmpty || task.due != nil {
                    HStack(spacing: 8) {
                        if task.openSubtasks > 0 {
                            marker(Text(verbatim: "\(task.openSubtasks)"), symbol: "checklist")
                                .accessibilityLabel("\(task.openSubtasks) Open Subtasks")
                        }
                        if showsParent, let parentTitle = task.parentTitle {
                            marker(
                                Text(AttributedString(title: parentTitle, links: .plain)),
                                symbol: "arrow.turn.down.right"
                            )
                            .lineLimit(1)
                            .truncationMode(.tail)
                            .opacity(0.7)
                        }
                        if !task.tags.isEmpty { TagPills(tags: task.tags.map(\.name)) }
                        if let due = task.due {
                            Spacer(minLength: 0)
                            DueText(due: due)
                                .layoutPriority(1)
                                .accessibilityIdentifier("task-due-text")
                        }
                    }
                    // No grey of its own: a nested one resolves differently in a `List`.
                    .font(.subheadline)
                }
            }
            if task.blocked {
                Spacer()
                Image(systemName: "lock.fill")
                    .foregroundStyle(.secondary)
                    .accessibilityLabel("Blocked")
            }
        }
        .frame(maxWidth: .infinity, alignment: .leading)  // the whole row opens the Task, not just its text
    }
}

/// Where a `TaskRow`'s Title starts, for a separator to line up with it.
struct TitleLeading: PreferenceKey {
    static let defaultValue: SwiftUI.Anchor<CGPoint>? = nil

    static func reduce(value: inout SwiftUI.Anchor<CGPoint>?, nextValue: () -> SwiftUI.Anchor<CGPoint>?) {
        value = value ?? nextValue()
    }
}
extension ListedTask {
    fileprivate func hasMarkers(showsParent: Bool) -> Bool {
        openSubtasks > 0 || (showsParent && parentTitle != nil)
    }

    fileprivate var priorityColor: Color { Self.color(ofPriority: priority) }

    /// The colour of a Priority's circle, in the rows and the palette.
    static func color(ofPriority priority: UInt8) -> Color {
        switch priority {
        case 1: .red
        case 2: .orange
        case 3: .blue
        default: .gray
        }
    }
}
