import Foundation
import Observation

/// What one Window shows of Notes: the Tag filter, the open Note, the match being revealed and the Note
/// just added. Each Window creates its own over the shared `NotesModel`, which keeps the Notes and tells
/// the Windows of what concerns them, so that a Note saved in one Window shows in the other's list.
@MainActor @Observable
final class NotesWindow {
    let model: NotesModel
    @ObservationIgnored private let defaults: UserDefaults?
    private static let noteKey = "notesLastNote"

    /// The Tag the user narrowed the list to, even if no Note carries it any more.
    private var chosenTag: String?

    /// The Tag the list is narrowed to; nil for "All Notes", which it drops back to once no Note
    /// carries its Tag.
    var tagFilter: String? {
        get { chosenTag.flatMap { model.tagsInUse.contains($0) ? $0 : nil } }
        set { chosenTag = newValue }
    }

    /// The Notes, newest changed first: those carrying the Tag filter, or all.
    var notes: [ListedNote] { model.notes(tagged: tagFilter) }

    /// The text the Command Menu found in the Body of Note `id`, as written there: that Note's
    /// editor scrolls to its first match and takes this (`takeRevealing`).
    var revealing: (id: String, text: String)?

    /// The text to scroll to in Note `id`, if any; asked for once. Another Note's editor gets nil.
    func takeRevealing(in id: String) -> String? {
        guard let revealing, revealing.id == id else { return nil }
        self.revealing = nil
        return revealing.text
    }

    /// The open Note's ID. Leaving a Note (opening another, or none) discards it if it is empty.
    var openID: String? {
        didSet {
            guard oldValue != openID else { return }
            if let oldValue { model.leave(id: oldValue, keeping: attachmentsInPlay) }
            attachmentsInPlay =
                openID.flatMap { model.note(id: $0) }.map { Set(attachmentTargets(text: $0.body)) } ?? []
            if openID != newID { newID = nil }
            defaults?.set(openID, forKey: Self.noteKey)
        }
    }

    /// The Attachments the open Note started with or added, until it is left.
    @ObservationIgnored private var attachmentsInPlay: Set<String> = []

    /// The Note just added and not yet left: its editor takes the focus on the Title.
    private(set) var newID: String?

    /// `defaults` holds the last Note, which opens again unless it is gone; `nil` remembers nothing.
    init(over model: NotesModel, remembering defaults: UserDefaults? = nil) {
        self.model = model
        self.defaults = defaults
        if let id = defaults?.string(forKey: Self.noteKey), model.note(id: id) != nil { openID = id }
        model.register(self)
    }

    /// What is pushed over the list, for a narrow window: the open Note's ID.
    var pushedPath: [String] {
        get { openID.map { [$0] } ?? [] }
        set { openID = newValue.last }
    }

    /// Adds an empty Note carrying the Tag filter and opens it, for its Title to be typed.
    func add() {
        guard let note = model.create(tags: tagFilter.map { [$0] } ?? []) else { return }
        newID = note.id
        openID = note.id
    }

    /// What the Body editor of the Note `id` keeps its Attachments with; those added stay until the
    /// Note is left, unless its Body shows them.
    func attachments(for id: String) -> AttachmentSource {
        AttachmentSource(
            add: { [self] in keep(model.addAttachment($0, to: id), in: id) },
            read: { [model] in model.attachment($0, of: id) },
            file: { [model] in model.store.attachmentFile(reference: $0).map(URL.init(fileURLWithPath:)) },
            addFile: { [self] in keep(model.addAttachment(file: $0, to: id), in: id) })
    }

    private func keep(_ reference: String?, in id: String) -> String? {
        if let reference, id == openID { attachmentsInPlay.insert(reference) }
        return reference
    }

    // MARK: Told by the model

    /// A Tag was renamed: the list follows it if it was narrowed to it.
    func tagRenamed(from old: String, to new: String) {
        if chosenTag == old { chosenTag = new }
    }

    /// Sync may have Deleted the open Note: it closes.
    func closeIfGone() {
        if let openID, model.note(id: openID) == nil { self.openID = nil }
    }
}

extension NotesWindow {
    /// The Window's Notes for this launch: it remembers the last Note. For UI tests and screenshots
    /// (`-UITesting…`) it opens the "Reading list" with `-UITestingOpenNote`, and remembers nothing.
    static func forLaunch(over model: NotesModel) -> NotesWindow {
        let arguments = ProcessInfo.processInfo.arguments
        guard arguments.contains(where: { $0.hasPrefix("-UITesting") }) else {
            return NotesWindow(over: model, remembering: .standard)
        }
        let window = NotesWindow(over: model)
        if arguments.contains("-UITestingOpenNote") {
            window.openID = window.notes.first { $0.title == "Reading list" }?.id
        }
        return window
    }
}
