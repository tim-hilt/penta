import Foundation
import Observation
import SwiftUI

/// What one Window shows of Tasks: the list (the Filters, or a Filter's Tasks), the Task sheet, the New
/// Task sheet and the Filter request. Each Window creates its own over the shared `TasksModel`, which tells
/// it of every change, so that a Task added in one Window shows in the other's list. It is published as the
/// focused scene value `\.tasksWindow`, which the Filter menu acts on.
@MainActor @Observable
final class TasksWindow {
    let model: TasksModel
    @ObservationIgnored private let defaults: UserDefaults?
    private static let lastListKey = "lastTasksList"

    /// The list shown; this Device opens on it again, as the last one shown in any Window.
    var list: TasksList = .filters {
        didSet {
            defaults?.set(list.stored, forKey: Self.lastListKey)
            reload()
        }
    }
    /// Whether the New Task sheet is open over the list shown; the Command Menu opens it too.
    var isAddingTask = false
    /// The Tasks of the open sheet's stack, by id, first opened first: a Blocker
    /// or Subtask opened from a Task is pushed on it. Empty when no sheet is open. Over the
    /// list shown, which opening a Blocker never changes. A Task that is no longer Open (Closed here
    /// or elsewhere, or Deleted) leaves it.
    private(set) var editing: [String] = [] {
        didSet {
            for id in editing where !oldValue.contains(id) {
                attachmentsInPlay.formUnion(model.task(id: id).map { attachmentTargets(text: $0.description) } ?? [])
            }
        }
    }
    /// Whether the New Task sheet or a Task's sheet is open over the list shown.
    var isShowingSheet: Bool { isAddingTask || !editing.isEmpty }
    /// The Attachments the open sheets started with or added, until `releaseAttachments`.
    @ObservationIgnored private var attachmentsInPlay: Set<String> = []
    /// Whether the sheet can't be left or popped: the Task on top was last
    /// saved with an empty Title, which keeps the stack as it is until it has one.
    private(set) var isLeavingBlocked = false
    /// The Groups of the Filter shown, in order: the Tasks without a Group first (no Tag), then one
    /// per Group-by Tag, empty or not. Empty while the Filters list is shown.
    private(set) var groups: [ListedGroup] = []
    /// The Tasks of the list shown, in their order, each followed by its Subtasks; none while the
    /// Filters list is shown. A Task in several Groups is in it once per Group.
    private(set) var tasks: [ListedTask] = []
    /// Whether the Filter shown is Grouped.
    var isGrouped: Bool { groups.count > 1 }

    /// What the Filter sheet or its Delete confirmation is open for; `nil` while neither is. Every
    /// entry point (a "+", a context menu, File › New Filter) sets it through the actions below.
    private(set) var filterRequest: FilterRequest?

    /// `defaults` holds the last list, which opens again unless it is a Filter that is gone; then the Filters
    /// list. `nil` remembers nothing.
    init(over model: TasksModel, remembering defaults: UserDefaults? = nil) {
        self.model = model
        self.defaults = defaults
        if let last = defaults?.string(forKey: Self.lastListKey).flatMap(TasksList.init(stored:)),
            last.filterID.map({ id in model.filters.contains { $0.id == id } }) ?? true
        {
            list = last
        }
        reload()
        model.register(self)
    }

    // MARK: The sheet

    /// Opens the sheet of the Open Task a link or address names, as the only one in the stack,
    /// over the list shown if it holds the Task, else over the first Filter in order that does. `nil` opens
    /// no sheet; an unknown or Closed `id` shows the Filters list.
    func openLinked(id: String?) {
        closeEditing()
        guard let id else { return }
        guard let task = model.task(id: id) else {
            list = .filters
            return
        }
        let candidates = [list] + model.filters.map { TasksList.filter($0.id) }
        let home = candidates.first { candidate in
            candidate.filterID.map { model.groups(ofFilter: $0).contains { $0.tasks.contains { $0.id == id } } }
                ?? false
        }
        if let home { list = home }
        startEditing(task)
    }

    /// Opens the sheet of an Open `task` of the list shown, as the only one in the stack.
    func startEditing(_ task: ListedTask) {
        editing = [task.id]
        isLeavingBlocked = false
    }

    /// Pushes the Open Task `id`, a Blocker, Subtask or Parent of the one on top, onto the
    /// stack, leaving the list shown as it is. The Task just below is popped to instead.
    /// False, changing nothing, if it is Closed or gone, or while the Title on top is empty.
    @discardableResult
    func open(id: String) -> Bool {
        guard !editing.isEmpty, !isLeavingBlocked, model.task(id: id) != nil else { return false }
        if editing.dropLast().last == id { editing.removeLast() } else { editing.append(id) }
        return true
    }

    /// Pops the Task on top. False, popping nothing, while its Title is empty or it is the last.
    @discardableResult
    func back() -> Bool {
        guard editing.count > 1, !isLeavingBlocked else { return false }
        editing.removeLast()
        return true
    }

    /// Closes the sheet, whatever the stack's depth.
    func closeEditing() {
        editing = []
        isLeavingBlocked = false
    }

    // MARK: Reading, observed by the views

    /// The Open Task `id` as last saved, whichever list shows it.
    func task(id: String) -> ListedTask? {
        tasks.first { $0.id == id } ?? model.task(id: id)
    }

    /// The direct Subtasks of the Open Task `id`, in Subtask order.
    func subtasks(of id: String) -> [ListedTask] {
        _ = tasks  // reloads change it: views asking for Subtasks update with the list
        return model.subtasks(of: id)
    }

    /// The Open Tasks of both lists `task` could be Blocked by (see the store).
    func blockerCandidates(for task: ListedTask) -> [ListedTask] {
        _ = tasks  // reloads change it: views asking for candidates update with the list
        return model.blockerCandidates(for: task)
    }

    /// The navigation path of the Tasks Context, rooted at the Filters list: the Filter shown, if any,
    /// is pushed on it. Going back (an empty path) shows the Filters list.
    var openFilterPath: [String] {
        get { list.filterID.map { [$0] } ?? [] }
        set { list = newValue.last.map { .filter($0) } ?? .filters }
    }

    // MARK: Changing Tasks from the list or sheet

    /// Quick Add for a new Task. In a Filter it starts with the Tags the Query requires, typed as
    /// Shortcuts, so that the Task stays there unless the user changes them.
    func newQuickAdd() -> TaskQuickAdd {
        let quickAdd = TaskQuickAdd()
        let tags = list.filterID.flatMap { try? model.store.requiredTags(id: $0) } ?? []
        if !tags.isEmpty { quickAdd.replace(start: 0, end: 0, with: tags.map { "@\($0) " }.joined()) }
        return quickAdd
    }

    /// Saves a Task of the sheet (see `TasksModel.edit`). Saving the one on top blocks leaving the sheet
    /// while its Title is empty.
    @discardableResult
    func edit(
        _ task: ListedTask, title: String, description: String, priority: UInt8, tags: [String], due: Due?
    ) -> Bool {
        guard model.edit(task, title: title, description: description, priority: priority, tags: tags, due: due)
        else { return false }
        if task.id == editing.last { isLeavingBlocked = title.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty }
        return true
    }

    /// Commits Quick Add's Shortcuts to a Task being edited: its Title without them, a Priority
    /// Shortcut replacing `priority`, its Tags added to `tags` (never removed), a day Shortcut
    /// replacing `due`, saved in one write like `edit`. Returns the Task as saved, or nil, changing nothing, if only Shortcuts were typed
    /// or the save failed.
    func commit(
        _ quickAdd: TaskQuickAdd, to task: ListedTask, description: String, priority: UInt8, tags: [String],
        due: Due?
    ) -> ListedTask? {
        guard !quickAdd.title().isEmpty else { return nil }
        let merged = tags + quickAdd.tags().filter { !tags.contains($0) }
        guard
            edit(
                task, title: quickAdd.title(), description: description, priority: quickAdd.priority() ?? priority,
                tags: merged, due: quickAdd.due() ?? due)
        else { return nil }
        return self.task(id: task.id)
    }

    // MARK: Attachments

    /// Keeps a picture beside the Tasks (see `TasksModel.addAttachment`), for this Window's sheets.
    func addAttachment(_ picture: Data) -> String? {
        let reference = model.addAttachment(picture)
        if let reference { attachmentsInPlay.insert(reference) }
        return reference
    }

    /// Keeps the Video at `file` beside the Tasks, copied, for this Window's sheets.
    func addAttachment(file: URL) -> String? {
        let reference = model.addAttachment(file: file)
        if let reference { attachmentsInPlay.insert(reference) }
        return reference
    }

    /// Ends what the sheets of Attachments started with or added: those no Description shows any
    /// more are Deleted. Call it once the sheet has saved for the last time.
    func releaseAttachments() {
        model.releaseAttachments(Array(attachmentsInPlay))
        attachmentsInPlay = []
    }

    /// What the Description editor keeps its Attachments with.
    var attachments: AttachmentSource {
        AttachmentSource(
            add: addAttachment, read: model.attachment, file: model.attachmentFile,
            addFile: { [self] in addAttachment(file: $0) })
    }

    // MARK: Sorting and moving in the Filter shown

    /// How the Filter shown is Sorted; `nil` on the Filters list.
    var sort: FilterSort? {
        model.filters.first { $0.id == list.filterID }?.sort
    }

    /// Sorts the Filter shown.
    func setSort(_ sort: FilterSort) {
        guard let id = list.filterID else { return }
        model.setSort(sort, ofFilter: id)
    }

    /// Moves the Task `id` to land before the row `before` of the Group `tag` (none: the Tasks
    /// without a Group) of the Filter shown; `nil`, to the end of it (see `TasksModel.move`).
    func move(_ id: String, before: String?, in tag: String? = nil) {
        guard let filter = list.filterID, groups.contains(where: { $0.tag == tag }) else { return }
        model.move(id, before: before, in: tag, ofFilter: filter)
    }

    /// Drops the Task `id`, dragged in the Group `tag`, at `zone` of the row `row` of that Group
    /// (`nil`: below its rows, which moves it to the end); see `RowDrop`.
    func drop(_ id: String, on row: String?, at zone: DropZone, in tag: String? = nil) {
        guard let rows = groups.first(where: { $0.tag == tag })?.tasks,
            let drop = RowDrop(dragging: id, on: row, at: zone, rows: rows.map(\.id))
        else { return }
        switch drop {
        case .move(let before): move(id, before: before, in: tag)
        case .onto(let parent):
            guard let task = rows.first(where: { $0.id == id }), let parent = rows.first(where: { $0.id == parent })
            else { return }
            dropOnto(task, parent: parent, in: tag)
        }
    }

    /// Makes `task`, dropped onto `parent` in the Group `tag`, a Subtask of `parent`
    /// (see `TasksModel.makeSubtask`).
    func dropOnto(_ task: ListedTask, parent: ListedTask, in tag: String? = nil) {
        guard let filter = list.filterID else { return }
        model.makeSubtask(task.id, of: parent.id, in: tag, ofFilter: filter)
    }

    // MARK: Filters

    /// Creates a Filter at the end of the Filters list and shows it. False, creating nothing, if the
    /// Title is empty, the Query can't be read (see `checkQuery`) or the Group by is refused (see `checkGroupBy`).
    @discardableResult
    func addFilter(title: String, query: String, groupBy: String = "") -> Bool {
        guard let filter = model.addFilter(title: title, query: query, groupBy: groupBy) else { return false }
        list = .filter(filter.id)
        return true
    }

    /// Opens the Filter sheet to create a Filter.
    func newFilter() { filterRequest = .new }

    /// Opens the Filter sheet to change `filter`.
    func edit(_ filter: Filter) { filterRequest = .edit(filter) }

    /// Asks whether to Delete `filter`.
    func confirmDeleting(_ filter: Filter) { filterRequest = .delete(filter) }

    /// Closes the Filter sheet or the confirmation, changing nothing.
    func closeFilterRequest() { filterRequest = nil }

    // MARK: Changes of the model

    /// Reads the list shown again, after the model changed; called by it. A Filter that is gone (Deleted
    /// here or by Sync) shows the Filters list instead, and Tasks no longer Open leave the sheet's stack.
    func reload() {
        if let id = list.filterID, !model.filters.contains(where: { $0.id == id }) {
            list = .filters  // reloads
            return
        }
        // Set only if it differs: the app's own writes reload too, and must not redraw.
        let shown = list.filterID.map(model.groups(ofFilter:)) ?? []
        if shown != groups {
            groups = shown
            tasks = shown.flatMap(\.tasks)
        }
        if !editing.isEmpty {
            let open = Set(model.openTasks().map(\.id))
            if editing.contains(where: { !open.contains($0) }) {
                editing.removeAll { !open.contains($0) }
                isLeavingBlocked = false
            }
        }
    }
}

extension FocusedValues {
    /// The focused Window's Tasks; nil while no Window is focused.
    @Entry var tasksWindow: TasksWindow?
}
