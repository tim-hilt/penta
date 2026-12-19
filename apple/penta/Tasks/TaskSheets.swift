import SwiftUI

extension View {
    /// The New Task and edit sheets, presented only while this view `isInFront`: on the Mac a
    /// sheet of a view under a pushed one waits until it shows again.
    func taskSheets(isInFront: Bool) -> some View {
        modifier(TaskSheets(isInFront: isInFront))
    }
}

private struct TaskSheets: ViewModifier {
    @Environment(TasksWindow.self) private var window
    let isInFront: Bool

    func body(content: Content) -> some View {
        content
            .sheet(isPresented: Binding(get: { isInFront && window.isAddingTask }, set: { window.isAddingTask = $0 })) {
                NewTaskSheet(window: window).themed().commandMenuLayer()
            }
            .sheet(
                isPresented: Binding(
                    get: { isInFront && !window.editing.isEmpty }, set: { if !$0 { window.closeEditing() } })
            ) { EditTaskSheet().themed().commandMenuLayer() }
    }
}

/// Asks for a Title and a Description; the Task is added. The sheet stays open after each
/// Add, cleared and focused for the next Task; Cancel or swiping down ends it. On iOS a bar
/// above the keyboard picks the Priority and Tags, showing what the Task will get, Shortcuts included.
private struct NewTaskSheet: View {
    @Environment(TasksModel.self) private var model
    @Environment(TasksWindow.self) private var window
    @Environment(\.dismiss) private var dismiss
    @State private var quickAdd: TaskQuickAdd
    /// Quick Add's Title, kept up to date by the field.
    @State private var title = ""
    @State private var description = ""
    /// The Priority picked from the menu, used unless Quick Add has a Priority Shortcut.
    @State private var pickedPriority: UInt8 = 4
    @State private var pickedTags: [String] = []
    /// What Quick Add's Shortcuts give, kept up to date by the field.
    @State private var shortcutPriority: UInt8?
    @State private var shortcutTags: [String] = []
    @State private var isPickingTags = false
    /// Changes per Task, so that the field redraws empty, and when a pick Ignores its Priority Shortcut;
    /// the field keeps its focus, and so the keyboard.
    @State private var revision = 0
    /// Only the Title's first appearance takes the focus, not a later one after scrolling.
    @State private var autofocusTitle = true

    init(window: TasksWindow) {
        _quickAdd = State(initialValue: window.newQuickAdd())
    }

    var body: some View {
        NavigationStack {
            Form {
                QuickAddField(
                    quickAdd: quickAdd, title: $title, revision: revision, refocusOnRevision: true,
                    autofocus: autofocusTitle, onAutofocus: { autofocusTitle = false },
                    onShortcutsChange: readShortcuts, onSubmit: add
                )
                .accessibilityIdentifier("task-title")
                .themedRows()
                MarkdownEditor(text: $description, placeholder: "Description", attachments: window.attachments)
                    .themedRows()
                    .accessibilityIdentifier("task-description")
            }
            .formStyle(.grouped)
            .navigationTitle("New Task")
            #if os(iOS)
                .navigationBarTitleDisplayMode(.inline)
            #endif
            .toolbar {
                ToolbarItem(placement: .cancellationAction) { Button("Cancel", role: .cancel) { dismiss() } }
                ToolbarItem(placement: .confirmationAction) {
                    Button("Add", role: .confirm, action: add).disabled(title.isEmpty)
                }
            }
        }
        #if os(iOS)
            // `ToolbarItemGroup(placement: .keyboard)` showed nothing over the Title's editor; an inset
            // rides above the keyboard just the same.
            .safeAreaInset(edge: .bottom, spacing: 0) {
                VStack(spacing: 0) {
                    TagChoiceBar()
                    HStack(spacing: 8) {
                        PriorityMenu(priority: Binding(get: { shortcutPriority ?? pickedPriority }, set: pickPriority))
                        TagsButton(tags: shownTags) { isPickingTags = true }
                        Spacer(minLength: 0)
                    }
                    .padding(.horizontal)
                    .padding(.vertical, 8)
                }
            }
            .sheet(isPresented: $isPickingTags) {
                TagPicker(selected: shownTags) { checked in
                    // The Title keeps the Shortcut Tags: deleting their `@` word removes them.
                    pickedTags = checked.filter { !shortcutTags.contains($0) }
                    isPickingTags = false
                }
            }
        #endif
        #if os(macOS)
            .frame(minWidth: 360)
        #endif
        .presentationDetents([.medium, .large])
        .onDisappear { window.releaseAttachments() }
    }

    /// The picked Tags, then the Shortcut Tags not among them.
    private var shownTags: [String] { pickedTags + shortcutTags.filter { !pickedTags.contains($0) } }

    private func readShortcuts() {
        shortcutPriority = quickAdd.priority()
        shortcutTags = quickAdd.tags()
    }

    /// A pick Ignores an earlier Priority Shortcut (the last action wins).
    private func pickPriority(_ priority: UInt8) {
        pickedPriority = priority
        quickAdd.ignorePriority()
        revision += 1
    }

    private func add() {
        guard model.add(quickAdd, description: description, priority: pickedPriority, tags: pickedTags) else {
            return
        }
        window.releaseAttachments()
        quickAdd = window.newQuickAdd()
        title = ""
        description = ""
        pickedPriority = 4
        pickedTags = []
        revision += 1
    }
}

/// The sheet over the list: a stack of Tasks following the model's, the Task
/// opened first at the bottom and each Blocker or Subtask opened from one pushed on it.
/// While the Title on top is empty the sheet can't be left.
private struct EditTaskSheet: View {
    @Environment(TasksModel.self) private var model
    @Environment(TasksWindow.self) private var window
    /// Dismisses the sheet, not a pushed form; its binding then empties the model's stack.
    @Environment(\.dismiss) private var dismiss
    @Environment(\.links) private var links

    /// The pushed Tasks; popping (Back, edge swipe) goes through the model, and so does pushing one that no
    /// other Window has open.
    private var pushed: Binding<[String]> {
        Binding(
            get: { Array(window.editing.dropFirst()) },
            set: { path in
                if path.count > window.editing.count - 1, let id = path.last {
                    links.open(.tasks, id: id) { window.open(id: id) }
                } else {
                    while window.editing.count > path.count + 1, window.back() {}
                }
            }
        )
    }

    @ViewBuilder private func form(_ id: String?) -> some View {
        // Its own identity per Task: a link may swap the bottom Task while the sheet stays.
        if let task = id.flatMap(window.task(id:)) { EditTaskForm(task: task, done: { dismiss() }).id(task.id) }
    }

    var body: some View {
        NavigationStack(path: pushed) {
            form(window.editing.first)
                .navigationDestination(for: String.self) { form($0) }
        }
        .safeAreaInset(edge: .bottom, spacing: 0) {
            VStack(spacing: 0) {
                #if os(iOS)
                    TagChoiceBar()
                #endif
                if !model.pendingCloses.isEmpty { ClosedToast(closings: model.pendingCloses) }
            }
        }
        .animation(.default, value: model.pendingCloses)
        .interactiveDismissDisabled(window.isLeavingBlocked)
        // After the forms' last save, which their own onDisappear does.
        .onDisappear { Task { window.releaseAttachments() } }
        #if os(macOS)
            .frame(minWidth: 360)
        #endif
        .presentationDetents([.medium, .large])
    }
}

/// Edits a Task, saving as it goes: Title and Description after a pause in typing
/// and when their field loses focus, everything else at once; the Tags are picked in their own
/// sheet. The Title is Quick Add: the pause saves it without pending Shortcuts, and Return, losing focus and leaving the view apply them. While the Title is empty the rest still
/// saves (the last saved Title stays), a hint shows, and the view can't be left.
/// `done` closes the whole sheet (the Mac's Done, the close button elsewhere). An Open Blocker, a Subtask or the Parent is a row that
/// opens its own form on top (the Parent just below is gone back to); Back then shows this one as last saved.
private struct EditTaskForm: View {
    @Environment(TasksModel.self) private var model
    @Environment(TasksWindow.self) private var window
    let task: ListedTask
    let done: () -> Void
    @State private var title: String
    /// The Title field's text with its Shortcuts; `title` is what it leaves of it.
    @State private var quickAdd: TaskQuickAdd
    @State private var quickAddRevision = 0
    @State private var description: String
    @State private var priority: UInt8
    @State private var tags: [String]
    @State private var due: Due?
    @State private var isPickingTags = false
    @State private var blockedBy: [Blocker]

    /// How long typing pauses before text is saved.
    private static let pause = Duration.milliseconds(500)

    init(task: ListedTask, done: @escaping () -> Void) {
        self.task = task
        self.done = done
        _title = State(initialValue: task.title)
        _quickAdd = State(initialValue: .fromTitle(title: task.title))
        _description = State(initialValue: task.description)
        _priority = State(initialValue: task.priority)
        _tags = State(initialValue: task.tags.map(\.name))
        _due = State(initialValue: task.due)
        _blockedBy = State(initialValue: task.blockedBy)
    }

    private var hasTitle: Bool { !title.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty }

    /// What the typing pause waits on.
    private var text: [String] { [title, description] }

    var body: some View {
        Form {
            Section {
                HStack(alignment: .top, spacing: 12) {
                    Button {
                        model.close(task, as: .done)
                    } label: {
                        Image(systemName: "circle")
                            .font(.title2)
                            .foregroundStyle(ListedTask.color(ofPriority: priority))
                    }
                    .buttonStyle(.plain)
                    .accessibilityLabel("Done")
                    .accessibilityIdentifier("task-done")
                    QuickAddField(
                        quickAdd: quickAdd, title: $title, revision: quickAddRevision, taskTags: tags,
                        autofocus: false, onSubmit: commitQuickAdd, onBlur: commitQuickAdd
                    )
                    .font(.title2.weight(.semibold))
                    .padding(.top, -8)  // the editor's own inset, so that the circle lines up with the text
                    .fixedSize(horizontal: false, vertical: true)  // as tall as its lines
                    .padding(.bottom, 4)  // the gap to the Description
                    .accessibilityIdentifier("task-title")
                }
                .listRowInsets(EdgeInsets(top: 8, leading: 16, bottom: 0, trailing: 16))
                if !hasTitle {
                    Text("A Task needs a Title.")
                        .font(.footnote)
                        .foregroundStyle(.secondary)
                }
                MarkdownEditor(
                    text: $description, placeholder: "Description", attachments: window.attachments, onBlur: save
                )
                .listRowInsets(EdgeInsets(top: 0, leading: 16, bottom: 8, trailing: 16))
                .accessibilityIdentifier("task-description")
                HStack(spacing: 8) {
                    PriorityMenu(priority: $priority)
                    TagsButton(tags: tags) { isPickingTags = true }
                    Spacer(minLength: 0)
                }
                .onChange(of: priority) {
                    quickAdd.ignorePriority()  // the last action wins
                    quickAddRevision += 1
                    save()
                }
            }
            .listRowBackground(Color.clear)
            .listRowSeparator(.hidden)
            DueSection(due: $due)
                .onChange(of: due) { save() }
            if let parent = task.parent {
                Section("Parent") {
                    NavigationLink(value: parent) {
                        Text(AttributedString(title: task.parentTitle ?? "", links: .plain))
                    }
                    .disabled(!hasTitle)
                    .accessibilityIdentifier("task-parent")
                }
                .themedRows()
            }
            SubtasksSection(task: task, canOpen: hasTitle)
            BlockedBySection(task: task, blockedBy: $blockedBy, canOpen: hasTitle)
        }
        .formStyle(.grouped)
        #if os(iOS)
            .contentMargins(.top, 0, for: .scrollContent)
        #endif
        // As last saved; only the back button's label on the Blocker's form, the bar itself shows
        // no title (the header has it).
        .navigationTitle(Text(AttributedString(title: task.title, links: .plain)))
        #if os(iOS)
            .navigationBarTitleDisplayMode(.inline)
        #endif
        .toolbar {
            #if os(iOS)
                ToolbarItem(placement: .principal) { Color.clear.accessibilityHidden(true) }
                if task.id == window.editing.first {
                    ToolbarItem(placement: .cancellationAction) {
                        Button(role: .close, action: done)
                            .disabled(!hasTitle)
                            .accessibilityIdentifier("close-task")
                    }
                }
                ToolbarItem(placement: .primaryAction) {
                    Menu("More", systemImage: "ellipsis") {
                        Button("Reject", systemImage: "xmark.circle", role: .destructive) {
                            model.close(task, as: .rejected)
                        }
                    }
                    .accessibilityIdentifier("task-more")
                }
            #endif
            #if os(macOS)
                ToolbarItem(placement: .confirmationAction) {
                    Button("Done", action: done).disabled(!hasTitle)
                }
            #endif
        }
        .onChange(of: hasTitle) { save() }  // keeps the model's Back and Blocker rules current
        .task(id: text) {
            guard (try? await Task.sleep(for: Self.pause)) != nil else { return }
            save()
        }
        .onDisappear {
            commitQuickAdd()
            save()
        }
        .sheet(isPresented: $isPickingTags) {
            TagPicker(selected: tags) {
                tags = $0
                isPickingTags = false
                save()
            }
        }
        .navigationBarBackButtonHidden(!hasTitle)
        .onAppear(perform: refresh)
    }

    /// Shows what is saved now: this Task may have been edited from a Blocker's form on top.
    private func refresh() {
        guard let saved = window.task(id: task.id) else { return }
        (title, description, priority, tags, due, blockedBy) =
            (saved.title, saved.description, saved.priority, saved.tags.map(\.name), saved.due, saved.blockedBy)
        startQuickAdd(from: saved.title)
    }

    private func startQuickAdd(from title: String) {
        quickAdd = .fromTitle(title: title)
        quickAddRevision += 1
    }

    /// Applies the Shortcuts in the Title field: they leave the field, the Priority and Tags buttons
    /// show the result. With none pending it just saves.
    private func commitQuickAdd() {
        guard quickAdd.priority() != nil || !quickAdd.tags().isEmpty || quickAdd.due() != nil,
            let saved = window.commit(
                quickAdd, to: task, description: description, priority: priority, tags: tags, due: due)
        else { return save() }
        (title, priority, tags, due) = (saved.title, saved.priority, saved.tags.map(\.name), saved.due)
        startQuickAdd(from: saved.title)
    }

    /// Saves what is edited, if the Tags are valid.
    private func save() {
        window.edit(task, title: title, description: description, priority: priority, tags: tags, due: due)
    }
}

/// A Task's Blocked by in its edit form: the Open Blockers, each opening its own form on top unless
/// `canOpen` is false, a swipe removing it, then the Tasks to add. Its own view, so that typing in
/// the form above doesn't look the candidates up again.
private struct BlockedBySection: View {
    @Environment(TasksModel.self) private var model
    @Environment(TasksWindow.self) private var window
    let task: ListedTask
    @Binding var blockedBy: [Blocker]
    let canOpen: Bool

    var body: some View {
        // Open Tasks it could be Blocked by, not yet chosen here.
        let chosen = Set(blockedBy.map(\.id))
        let candidates = window.blockerCandidates(for: task).filter { !chosen.contains($0.id) }
        Section("Blocked by") {
            ForEach(blockedBy, id: \.id) { blocker in
                NavigationLink(value: blocker.id) { Text(AttributedString(title: blocker.title, links: .plain)) }
                    .disabled(!canOpen)
                    .swipeActions(edge: .trailing) {
                        SwipeAction("Remove", systemImage: "minus", role: .destructive) {
                            blockedBy.removeAll { $0.id == blocker.id }
                            save()
                        }
                    }
                    .swipeActionRow()
            }
            if !candidates.isEmpty {
                Menu("Add Blocker") {
                    ForEach(candidates) { candidate in
                        Button {
                            blockedBy.append(Blocker(id: candidate.id, title: candidate.title))
                            save()
                        } label: {
                            Text(AttributedString(title: candidate.title, links: .plain))
                        }
                    }
                }
                .accessibilityIdentifier("task-add-blocker")
            }
        }
        .themedRows()
    }

    private func save() {
        model.setBlockedBy(task, to: blockedBy.map(\.id))
    }
}

/// The Priority button of a Task's sheet: its circle and "P n", a menu of the four Priorities.
private struct PriorityMenu: View {
    @Binding var priority: UInt8

    var body: some View {
        Menu {
            // As in the row's palette, `tint` colours the circles.
            Picker("Priority", selection: $priority) {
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
        } label: {
            Label {
                Text(verbatim: "P\(priority)")
            } icon: {
                Image(systemName: "circle.fill").foregroundStyle(ListedTask.color(ofPriority: priority))
            }
        }
        .buttonStyle(.glass)
        .accessibilityIdentifier("task-priority")
    }
}

/// The Tags button of a Task's sheet: the Tags as pills, or "Add Tags"; it opens the Tag picker.
private struct TagsButton: View {
    let tags: [String]
    let action: () -> Void

    var body: some View {
        Button(action: action) {
            if tags.isEmpty {
                Label("Add Tags", systemImage: "tag")
            } else {
                HStack(spacing: 6) {
                    Image(systemName: "tag")
                    TagPills(tags: tags)
                }
            }
        }
        .buttonStyle(.glass)
        .accessibilityIdentifier("task-tags")
    }
}
