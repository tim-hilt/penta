import Foundation
import Observation

/// What the Tasks Context shows: the list of Filters, or the Tasks a Filter (by ID) matches.
enum TasksList: Hashable {
    /// The Filters list.
    case filters
    case filter(String)

    /// The Filter's ID, if it is a Filter.
    var filterID: String? {
        if case .filter(let id) = self { id } else { nil }
    }

    /// The list as stored on a Device: `filters` or `filter:<id>`.
    var stored: String {
        switch self {
        case .filters: "filters"
        case .filter(let id): "filter:\(id)"
        }
    }

    init?(stored: String) {
        switch stored {
        case "filters": self = .filters
        case _ where stored.hasPrefix("filter:"): self = .filter(String(stored.dropFirst("filter:".count)))
        default: return nil
        }
    }
}

/// How a Task is Closed; the toast tells which.
enum Closing {
    case done, rejected
}

/// What the Filter sheet or its Delete confirmation is open for.
enum FilterRequest: Identifiable {
    case new
    case edit(Filter)
    case delete(Filter)

    /// Distinguishes the sheets: one per Filter edited.
    var id: String {
        switch self {
        case .new: "new"
        case .edit(let filter), .delete(let filter): filter.id
        }
    }
}

/// The Tasks Context's state: the list being shown, from the core's store.
@MainActor @Observable
final class TasksModel {
    let store: TaskStore
    /// The folder `store` keeps the Tasks in, to watch for changes from outside; nil watches none.
    private let folder: URL?
    private let revertWindow: Duration
    private var commitTimer: Task<Void, Never>?
    @ObservationIgnored private let defaults: UserDefaults?
    /// Registers the Due notifications after every change; nil registers none (tests, UI tests).
    let notifier: DueNotifier?
    private static let lastListKey = "lastTasksList"

    /// The list shown; this Device opens on it again.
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
    /// list shown, which opening a Blocker never changes.
    private(set) var editing: [String] = [] {
        didSet {
            for id in editing where !oldValue.contains(id) {
                attachmentsInPlay.formUnion(task(id: id).map { attachmentTargets(text: $0.description) } ?? [])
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
    /// Every Filter, in the Filters list's order.
    private(set) var filters: [Filter] = []
    /// Every known Tag with its Tag Color and Relevance, by Relevance, whether or not a Task carries it.
    private(set) var allTags: [TagEntry] = []

    /// Opens the sheet of the Open Task a link or address names, as the only one in the stack,
    /// over the list shown if it holds the Task, else over the first Filter in order that does. `nil` opens
    /// no sheet; an unknown or Closed `id` shows the Filters list.
    func openLinked(id: String?) {
        closeEditing()
        guard let id else { return }
        let candidates = [list] + filters.map { TasksList.filter($0.id) }
        guard let task = task(id: id) else {
            list = .filters
            return
        }
        if let home = candidates.first(where: { tasks(in: $0).contains { $0.id == id } }) { list = home }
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
        guard !editing.isEmpty, !isLeavingBlocked, task(id: id) != nil else { return false }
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

    /// The Open Task `id` as last saved, whichever list shows it.
    func task(id: String) -> ListedTask? {
        tasks.first { $0.id == id } ?? openTasks().first { $0.id == id }
    }

    /// Every Open Task, Subtasks included.
    private func openTasks() -> [ListedTask] {
        (try? store.tasks()) ?? []
    }

    /// The Groups `list` shows; none for the Filters list.
    private func groups(in list: TasksList) -> [ListedGroup] {
        list.filterID.flatMap { try? store.filterGroups(id: $0, now: .current) } ?? []
    }

    /// The Tasks `list` shows, in its order; none for the Filters list.
    private func tasks(in list: TasksList) -> [ListedTask] {
        groups(in: list).flatMap(\.tasks)
    }

    /// The direct Subtasks of the Open Task `id`, in Subtask order.
    func subtasks(of id: String) -> [ListedTask] {
        _ = tasks  // reloads change it: views asking for Subtasks update with the list
        return (try? store.subtasks(parent: id)) ?? []
    }

    /// The Closes that can still be Reverted, all at once, first made first; for the toast.
    private(set) var pendingCloses: [Closing] = []

    /// The name of a list: a Filter's Title, or "Filters".
    func title(of list: TasksList) -> String {
        switch list {
        case .filters: String(localized: "Filters")
        case .filter(let id): filters.first { $0.id == id }?.title ?? ""
        }
    }

    /// The navigation path of the Tasks Context, rooted at the Filters list: the Filter shown, if any,
    /// is pushed on it. Going back (an empty path) shows the Filters list.
    var openFilterPath: [String] {
        get { list.filterID.map { [$0] } ?? [] }
        set { list = newValue.last.map { .filter($0) } ?? .filters }
    }

    /// The Closes are saved once `revertWindow` has passed since the last. `defaults` holds the last
    /// list, which opens again unless it is a Filter that is gone; then the Filters list. `nil` remembers
    /// nothing. `notifier` registers the Due notifications. `folder` is where `store` keeps the Tasks.
    init(
        store: TaskStore, folder: URL? = nil, revertWindow: Duration = .seconds(5),
        defaults: UserDefaults? = nil, notifier: DueNotifier? = nil
    ) {
        self.store = store
        self.folder = folder
        self.notifier = notifier
        self.revertWindow = revertWindow
        self.defaults = defaults
        reload()
        if let last = defaults?.string(forKey: Self.lastListKey).flatMap(TasksList.init(stored:)),
            last.filterID.map({ id in filters.contains { $0.id == id } }) ?? true
        {
            list = last
        } else {
            list = .filters
        }
        notifier?.onDone = { [weak self] in self?.markDone(id: $0) }
    }

    /// Quick Add for a new Task. In a Filter it starts with the Tags the Query requires, typed as
    /// Shortcuts, so that the Task stays there unless the user changes them.
    func newQuickAdd() -> TaskQuickAdd {
        let quickAdd = TaskQuickAdd()
        let tags = list.filterID.flatMap { try? store.requiredTags(id: $0) } ?? []
        if !tags.isEmpty { quickAdd.replace(start: 0, end: 0, with: tags.map { "@\($0) " }.joined()) }
        return quickAdd
    }

    /// Adds a Task, with a Description, Priority, Tags and Due date if given.
    /// False, adding nothing, if the Title is empty, a Tag invalid or the Due date impossible.
    @discardableResult
    func add(
        title: String, description: String = "", priority: UInt8 = 4, tags: [String] = [], due: Due? = nil
    ) -> Bool {
        guard
            let task = try? store.create(
                title: title, priority: priority, tags: tags, due: due)
        else {
            return false
        }
        if due != nil { notifier?.requestPermission() }
        describe(task, description)
        reload()
        return true
    }

    /// Adds the Task Quick Add describes. A Priority Shortcut in it replaces the picked `priority`
    /// (a pick made after it Ignored the Shortcut), its Tags join the picked `tags` and its day, with
    /// the time if any, is the Due date.
    /// False, adding nothing, if the Title is empty or a Tag invalid.
    @discardableResult
    func add(_ quickAdd: TaskQuickAdd, description: String, priority: UInt8, tags: [String]) -> Bool {
        add(
            title: quickAdd.title(), description: description, priority: quickAdd.priority() ?? priority,
            tags: tags + quickAdd.tags().filter { !tags.contains($0) }, due: quickAdd.due())
    }

    /// Adds a Subtask under `parent`, with a Description, Priority, Tags and Due date if given, and shows it.
    /// False, adding nothing, if the Title is empty, a Tag invalid or the Due date impossible.
    @discardableResult
    func addSubtask(
        title: String, description: String = "", priority: UInt8 = 4, tags: [String] = [], due: Due? = nil,
        under parent: ListedTask
    ) -> Bool {
        guard
            let task = try? store.createSubtask(
                parent: parent.id, title: title, priority: priority, tags: tags, due: due)
        else { return false }
        if due != nil { notifier?.requestPermission() }
        describe(task, description)
        reload()
        return true
    }

    /// Keeps a picture beside the Tasks, as `StoredImage` stores it; the
    /// reference for the Description. Nil if it is no image.
    func addAttachment(_ picture: Data) -> String? {
        let reference = StoredImage.bytes(of: picture).flatMap { try? store.addAttachment(bytes: $0) }
        if let reference { attachmentsInPlay.insert(reference) }
        return reference
    }

    /// Ends what the sheets of Attachments started with or added: those no Description shows any
    /// more are Deleted. Call it once the sheet has saved for the last time.
    func releaseAttachments() {
        try? store.releaseAttachments(references: Array(attachmentsInPlay))
        attachmentsInPlay = []
    }

    /// Keeps the Video at `file` beside the Tasks, copied; the reference for the Description. Nil if it
    /// is no MP4 or MOV.
    func addAttachment(file: URL) -> String? {
        let reference = try? store.addAttachmentFile(path: file.path)
        if let reference { attachmentsInPlay.insert(reference) }
        return reference
    }

    /// The bytes of the Attachment `reference` names.
    func attachment(_ reference: String) -> Data? { try? store.readAttachment(reference: reference) }

    /// What the Description editor keeps its Attachments with.
    var attachments: AttachmentSource {
        AttachmentSource(
            add: addAttachment, read: attachment,
            file: { [store] in store.attachmentFile(reference: $0).map(URL.init(fileURLWithPath:)) },
            addFile: { [self] in addAttachment(file: $0) })
    }

    /// Gives a Task just created its Description, if any.
    private func describe(_ task: ListedTask, _ description: String) {
        guard !description.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty else { return }
        _ = try? store.edit(
            id: task.id, title: task.title, description: description, priority: task.priority,
            tags: task.tags.map(\.name), due: task.due)
    }

    /// Saves a Task's Title, Description, Priority, Tags and Due date exactly as given (nil clears
    /// it), in one write. The store trims the Title, and an empty one keeps the saved Title and saves
    /// the rest. False, saving nothing, if a Tag is invalid or the Due date impossible. The store
    /// writes only what differs, so saving twice is quiet.
    @discardableResult
    func edit(
        _ task: ListedTask, title: String, description: String, priority: UInt8, tags: [String], due: Due?
    ) -> Bool {
        guard
            (try? store.edit(
                id: task.id, title: title, description: description, priority: priority, tags: tags, due: due))
                != nil
        else { return false }
        if due != nil && due != task.due { notifier?.requestPermission() }
        if task.id == editing.last { isLeavingBlocked = title.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty }
        reload()
        return true
    }

    /// Sets only the Priority of a Task, as saved now (not as `task`, which may be stale); writes
    /// nothing if it is the one saved. Leaves the edit stack alone, so changing a Subtask from its
    /// row never disturbs its Parent's open form.
    func setPriority(_ task: ListedTask, to priority: UInt8) {
        let saved = current(task)
        guard saved.priority != priority else { return }
        _ = try? store.edit(
            id: saved.id, title: saved.title, description: saved.description, priority: priority,
            tags: saved.tags.map(\.name), due: saved.due)
        reload()
    }

    /// Adds `tag` to a Task if it lacks it, else removes it; as saved now (not as `task`, which may
    /// be stale). Changes nothing else and leaves the edit stack alone, like `setPriority`. A new Tag
    /// becomes known. False, saving nothing, if the Tag is invalid.
    @discardableResult
    func toggleTag(_ task: ListedTask, _ tag: String) -> Bool {
        guard isValidTag(tag: tag) else { return false }
        let saved = current(task)
        let names = saved.tags.map(\.name)
        let done =
            names.contains(tag)
            ? (try? store.removeTag(id: saved.id, tag: tag)) != nil
            : (try? store.edit(
                id: saved.id, title: saved.title, description: saved.description, priority: saved.priority,
                tags: names + [tag], due: saved.due)) != nil
        reload()
        return done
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

    /// Makes a Task Blocked by exactly the Tasks `ids`, in one write. False, saving nothing, if one is
    /// refused, which `blockerCandidates` never offers.
    @discardableResult
    func setBlockedBy(_ task: ListedTask, to ids: [String]) -> Bool {
        guard (try? store.setBlockedBy(id: task.id, blockers: ids)) != nil else { return false }
        reload()
        return true
    }

    /// The Open Tasks of both lists `task` could be Blocked by (see the store).
    func blockerCandidates(for task: ListedTask) -> [ListedTask] {
        _ = tasks  // reloads change it: views asking for candidates update with the list
        return (try? store.blockerCandidates(id: task.id)) ?? []
    }

    /// How the Filter shown is Sorted; `nil` on the Filters list.
    var sort: FilterSort? {
        filters.first { $0.id == list.filterID }?.sort
    }

    /// Sorts the Filter shown (see the store: Manual keeps the order shown, a key from Manual discards it).
    func setSort(_ sort: FilterSort) {
        guard let id = list.filterID else { return }
        try? store.setSort(id: id, sort: sort, now: .current)
        reload()
    }

    /// Moves the Task `id` to land before the row `before` of the Group `tag` (none: the Tasks
    /// without a Group); `nil`, to the end of it. Only that Group's order changes. The Parent stays.
    /// A Subtask passing a sibling also moves in its Subtask order. In a Sorted Filter, a drop out
    /// of the Task's Priority group turns it Manual.
    func move(_ id: String, before: String?, in tag: String? = nil) {
        guard let filter = list.filterID, groups.contains(where: { $0.tag == tag }) else { return }
        try? store.moveInFilter(id: filter, group: tag, task: id, before: before, now: .current)
        reload()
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

    /// Makes `task`, dropped onto `parent` in the Group `tag`, a Subtask of `parent`, keeping its
    /// Tags; in Manual order it moves just below `parent`'s Subtasks. Refused for `parent` being
    /// `task` or one of its Subtasks.
    func dropOnto(_ task: ListedTask, parent: ListedTask, in tag: String? = nil) {
        guard let filter = list.filterID else { return }
        try? store.makeSubtaskInFilter(id: filter, group: tag, task: task.id, parent: parent.id, now: .current)
        reload()
    }

    /// Moves the Subtask at `source` of `subtasks(of: parent)` to land before the one at
    /// `destination` (`onMove`'s meaning); past the last, after it. It stays among its siblings.
    func moveSubtask(of parent: String, from source: IndexSet, to destination: Int) {
        let siblings = subtasks(of: parent)
        guard let index = source.first, index != destination else { return }
        let target = destination < siblings.count ? siblings[destination] : nil
        _ = try? store.moveSubtask(id: siblings[index].id, before: target?.id)
        reload()
    }

    /// Closes a Task with its Open Subtasks: they leave the lists and the sheet's stack at once,
    /// but nothing is saved until `commit`, `revertWindow` after the last Close.
    func close(_ task: ListedTask, as closing: Closing) {
        guard closeOpen(id: task.id) else { return reload() }
        pendingCloses.append(closing)
        commitTimer?.cancel()
        commitTimer = Task { [revertWindow] in
            try? await Task.sleep(for: revertWindow)
            if !Task.isCancelled { commit() }
        }
    }

    /// Closes the Open Task `id` as Done with its Open Subtasks and saves at once, with any pending
    /// Closes, leaving nothing to Revert (a notification's Done action). Nothing if it is Closed or gone.
    func markDone(id: String) {
        if closeOpen(id: id) { commit() }
    }

    /// Closes `id` with its Open Subtasks, unsaved, and takes them off the sheet's stack; false if it
    /// wasn't Open.
    private func closeOpen(id: String) -> Bool {
        guard (try? store.close(id: id)) != nil else { return false }
        reload()
        let open = Set(openTasks().map(\.id))
        if editing.contains(where: { !open.contains($0) }) {
            editing.removeAll { !open.contains($0) }
            isLeavingBlocked = false
        }
        return true
    }

    /// Takes every pending Close back, as if none happened.
    func revert() {
        commitTimer?.cancel()
        store.revert()
        pendingCloses = []
        reload()
    }

    /// Saves the pending Closes.
    func commit() {
        commitTimer?.cancel()
        try? store.commit()
        pendingCloses = []
        reload()
    }

    /// Creates a Filter at the end of the Filters list and shows it. False, creating nothing, if the
    /// Title is empty, the Query can't be read (see `checkQuery`) or the Group by is refused (see `checkGroupBy`).
    @discardableResult
    func addFilter(title: String, query: String, groupBy: String = "") -> Bool {
        guard let filter = try? store.createFilter(title: title, query: query, groupBy: groupBy, now: .current) else {
            return false
        }
        reload()
        list = .filter(filter.id)
        return true
    }

    /// What the Filter sheet or its Delete confirmation is open for; `nil` while neither is. Every
    /// entry point (a "+", a context menu, File › New Filter) sets it through the actions below.
    private(set) var filterRequest: FilterRequest?

    /// Opens the Filter sheet to create a Filter.
    func newFilter() { filterRequest = .new }

    /// Opens the Filter sheet to change `filter`.
    func edit(_ filter: Filter) { filterRequest = .edit(filter) }

    /// Asks whether to Delete `filter`.
    func confirmDeleting(_ filter: Filter) { filterRequest = .delete(filter) }

    /// Closes the Filter sheet or the confirmation, changing nothing.
    func closeFilterRequest() { filterRequest = nil }

    /// Changes a Filter's Title, Query and Group by. False, changing nothing, if `addFilter` would refuse them.
    @discardableResult
    func editFilter(_ id: String, title: String, query: String, groupBy: String) -> Bool {
        guard (try? store.editFilter(id: id, title: title, query: query, groupBy: groupBy, now: .current)) != nil else {
            return false
        }
        reload()
        return true
    }

    /// Deletes a Filter; no Task changes. Showing it, the Filters list shows instead.
    func deleteFilter(_ id: String) {
        try? store.deleteFilter(id: id)
        reload()
    }

    /// Moves the Filter at `source` to land before the one at `destination` of `filters`
    /// (`onMove`'s meaning); past the last, to the end.
    func moveFilters(from source: IndexSet, to destination: Int) {
        guard let index = source.first, index != destination else { return }
        let target = destination < filters.count ? filters[destination] : nil
        try? store.moveFilter(id: filters[index].id, before: target?.id)
        reload()
    }

    /// What is wrong with the Query `text`, or which Tags it names that don't exist; saves nothing.
    func checkQuery(_ text: String) -> QueryCheck { store.checkQuery(text: text) }

    /// Why the Group-by `text` (`@work @private`) can't be saved; `nil` if it can. Saves nothing.
    func checkGroupBy(_ text: String) -> String? { store.checkGroupBy(text: text) }

    /// `text` as a Query may be typed: lowercase, without characters neither a Tag nor the Query hold.
    static func allowedQueryText(_ text: String) -> String { typedQuery(text: text) }

    /// The known Tags to suggest for the Tag being typed at the end of the Query `text`, as Quick Add
    /// suggests them; none if it doesn't end in one.
    func suggestQueryTags(_ text: String) -> [String] {
        guard let word = unfinishedQueryTag(text: text) else { return [] }
        return suggestTags(word, leaveOut: []).matches
    }

    /// The known Tags to suggest for the Tag being typed at the end of the Group-by `text`, leaving out
    /// those already listed in it; none if it doesn't end in one.
    func suggestGroupByTags(_ text: String) -> [String] {
        guard let word = unfinishedQueryTag(text: text) else { return [] }
        let listed = text.dropLast(word.count + 1).split(whereSeparator: \.isWhitespace)
            .map { String($0.drop { $0 == "@" }) }
        return suggestTags(word, leaveOut: listed).matches
    }

    /// The Query `text` with the Tag being typed at its end completed to `tag`.
    static func completingQuery(_ text: String, with tag: String) -> String {
        let word = unfinishedQueryTag(text: text) ?? ""
        return String(text.dropLast(word.count)) + tag
    }

    /// Gives a Tag the Tag Color `color` (`#rrggbb`), or Default for nil; the lists show it at once.
    func setTagColor(_ tag: String, to color: String?) {
        try? store.setTagColor(tag: tag, color: color)
        reload()
    }

    /// Deletes a Tag: it is Removed from every Task, Open or Closed, and every Filter's Group by, and
    /// its Tag Color is forgotten.
    func deleteTag(_ tag: String) {
        try? store.deleteTag(tag: tag)
        reload()
    }

    /// Whether `renameTag` accepts `new` for `old`: a valid name that differs from `old`.
    func canRenameTag(_ old: String, to new: String) -> Bool {
        new != old && isValidTag(tag: new)
    }

    /// Whether renaming onto `new` merges into a Tag that exists already, which the user is asked first.
    func mergesTag(_ new: String) -> Bool { allTags.contains { $0.name == new } }

    /// Renames a Tag on every Task, Note and Bookmark, keeping its Tag Color and Relevance. Onto an
    /// existing Tag it merges: that Tag keeps its Tag Color and the Relevances add up. False,
    /// changing nothing, if `new` isn't a valid name or is unchanged.
    @discardableResult
    func renameTag(_ old: String, to new: String, notes: NotesModel, bookmarks: BookmarksModel) -> Bool {
        guard canRenameTag(old, to: new) else { return false }
        defer {
            reload()
            notes.tagRenamed(from: old, to: new)
            bookmarks.tagRenamed(from: old, to: new)
        }
        return
            (try? penta.renameTag(
                tasks: store, notes: notes.store, bookmarks: bookmarks.store, old: old, new: new)) != nil
    }

    /// Resets a Tag's Relevance to 0, which puts it after the Tags used since.
    func resetTagRelevance(_ tag: String) {
        try? store.resetTagRelevance(tag: tag)
        refreshTags()
    }

    /// Reads the known Tags again, after another Context put a new one on an Item.
    func refreshTags() { allTags = store.tags() }

    /// The Tag Color of a Tag by name; Default if it isn't known.
    func tagEntry(_ name: String) -> TagEntry {
        allTags.first { $0.name == name } ?? TagEntry(name: name, color: nil, relevance: 0)
    }

    /// What a Tag field offers for the typed `query`, leaving out the Tags the
    /// Task has: known Tags starting with it, then containing it, and whether to offer Create.
    func suggestTags(_ query: String, leaveOut: [String]) -> TagSuggestions {
        (try? store.suggestTags(query: query, leaveOut: leaveOut)) ?? TagSuggestions(matches: [], create: false)
    }

    /// `text` without the characters a Tag can never contain.
    static func allowedTagText(_ text: String) -> String { stripForbiddenTagCharacters(text: text) }

    /// Sync wrote or deleted Task files, or the day or zone changed (which a Filter on dates
    /// follows): the list shows what is there now.
    func syncDidChange() { reload() }

    /// Reloads whenever a Task file is created, replaced or Deleted in the folder, by the CLI or
    /// anyone else, until the calling task is cancelled. Meant for as long as the app is open.
    func followChangesFromOutside() async {
        guard let folder else { return }
        let changes = FolderChanges.stream(of: folder)
        reload()  // after the watching starts, so that no change falls in between
        for await _ in changes { reload() }
    }

    /// `task` as last saved, if it is in either list; else as given.
    private func current(_ task: ListedTask) -> ListedTask {
        self.task(id: task.id) ?? task
    }

    /// Reads the list shown and the Filters again; a Filter that is gone (Deleted here or by Sync)
    /// shows the Filters list instead.
    private func reload() {
        let all = (try? store.filters(now: .current)) ?? []
        if all != filters { filters = all }
        if let id = list.filterID, !filters.contains(where: { $0.id == id }) {
            list = .filters  // reloads
            return
        }
        // Each is set only if it differs: the app's own writes reload too, and must not redraw.
        let shown = groups(in: list)
        if shown != groups {
            groups = shown
            tasks = shown.flatMap(\.tasks)
        }
        let known = store.tags()
        if known != allTags { allTags = known }
        if let notifier, let plan = try? store.notifications(now: .current) { notifier.register(plan) }
    }
}

extension ListedTask: Identifiable {}
extension Filter: Identifiable {}

extension FilterSort {
    /// The Direction of a Sorted Filter; `nil` in Manual order.
    var direction: Direction? {
        switch self {
        case .manual: nil
        case .priority(let direction), .due(let direction): direction
        }
    }

    /// The same Sort key in `direction`.
    func with(direction: Direction) -> FilterSort {
        switch self {
        case .manual: .manual
        case .priority: .priority(direction)
        case .due: .due(direction)
        }
    }
}
