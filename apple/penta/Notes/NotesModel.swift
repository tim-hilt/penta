import Foundation
import Observation

#if canImport(AppKit)
    import AppKit
#elseif canImport(UIKit)
    import UIKit
#endif

/// The Notes: their files, Tags and operations, from the core's store. What a Window shows of them (the Tag
/// filter, the open Note) is in its `NotesWindow`. It only forwards to the store; every Notes rule lives in the core.
@MainActor @Observable
final class NotesModel {
    let store: NoteStore

    /// The Notes by the Tag they are narrowed to (nil: all), and the Tags in use, read since the files
    /// last changed; read again on demand.
    @ObservationIgnored private var listed: [String?: [ListedNote]] = [:]
    @ObservationIgnored private var used: [String]?

    /// The Tags some Note carries, by Relevance: what a list can be narrowed to.
    var tagsInUse: [String] {
        _ = changes
        if let used { return used }
        let tags = (try? store.tagsInUse()) ?? []
        used = tags
        return tags
    }

    /// Grows when the files change, so that views asking for `notes(tagged:)` read them again.
    private var changes = 0

    /// How often Sync changed the files: when it grows, an open editor takes the Note as saved.
    private(set) var syncs = 0

    @ObservationIgnored private let windows = NSHashTable<NotesWindow>.weakObjects()

    init(store: NoteStore) {
        self.store = store
    }

    /// Tells `window` of every change to the files that concerns what it shows.
    func register(_ window: NotesWindow) { windows.add(window) }

    // MARK: Notes

    /// Adds an empty Note carrying `tags`.
    func create(tags: [String]) -> Note? {
        defer { filesChanged() }
        return try? store.create(tags: tags)
    }

    /// A Window left the Note `id`: it is discarded if empty, and its Attachments that no longer appear
    /// in `references` are Deleted.
    func leave(id: String, keeping references: Set<String>) {
        try? store.releaseAttachments(id: id, references: Array(references))
        try? store.discardIfEmpty(id: id)
        filesChanged()
    }

    /// The Note `id` as last saved.
    func note(id: String) -> Note? { try? store.read(id: id) }

    /// Saves the Title and Body as typed. The views of the list hear of it once typing pauses, so that
    /// a keystroke doesn't read every Note again; `notes`, asked for, is as saved.
    func save(id: String, title: String, body: String) {
        guard (try? store.edit(id: id, title: title, body: body)) != nil else { return }
        // Its Tags are as they were.
        listed = [:]
        listChange?.cancel()
        listChange = Task { [weak self] in
            guard (try? await Task.sleep(for: .milliseconds(500))) != nil else { return }
            self?.changes += 1
        }
    }

    /// Tells the views of the list of the saves of a typing burst, once it pauses.
    @ObservationIgnored private var listChange: Task<Void, Never>?

    /// Gives the Note exactly `tags`, in one write; an invalid Tag saves nothing.
    func setTags(_ tags: [String], of id: String) {
        _ = try? store.setTags(id: id, tags: tags)
        filesChanged()
    }

    /// Takes `tag` off every Note, as part of Delete a Tag.
    func removeTagEverywhere(_ tag: String) {
        try? store.removeTagEverywhere(tag: tag)
        filesChanged()
    }

    /// A Tag was renamed on the Notes' files: the Windows follow it if they were narrowed to it.
    func tagRenamed(from old: String, to new: String) {
        for window in windows.allObjects { window.tagRenamed(from: old, to: new) }
        filesChanged()
    }

    /// The Note as text to copy: its Title, then its Body after a blank line; either may be missing.
    func copyText(id: String) -> String {
        guard let note = note(id: id) else { return "" }
        return [note.title, note.body].filter { !$0.isEmpty }.joined(separator: "\n\n")
    }

    /// Puts the Note's text on the clipboard.
    func copy(id: String) {
        let text = copyText(id: id)
        #if os(macOS)
            NSPasteboard.general.clearContents()
            NSPasteboard.general.setString(text, forType: .string)
        #else
            UIPasteboard.general.string = text
        #endif
    }

    /// Whether Deleting the Note asks first: its Body has text.
    func confirmsDelete(id: String) -> Bool {
        !(note(id: id)?.body.isEmpty ?? true)
    }

    /// Deletes the Note; where it is open, it closes.
    func delete(id: String) {
        for window in windows.allObjects where window.openID == id { window.openID = nil }
        try? store.delete(id: id)
        filesChanged()
    }

    // MARK: Attachments

    /// Keeps a picture beside the Note `id`, as `StoredImage` stores it; the reference for its Body. Nil
    /// if it is no image.
    func addAttachment(_ picture: Data, to id: String) -> String? {
        StoredImage.bytes(of: picture).flatMap { try? store.addAttachment(id: id, bytes: $0) }
    }

    /// Keeps the Video at `file` beside the Note `id`, copied; the reference for its Body. Nil if it is
    /// no MP4 or MOV.
    func addAttachment(file: URL, to id: String) -> String? {
        try? store.addAttachmentFile(id: id, path: file.path)
    }

    /// The bytes of the Attachment `reference` names beside the Note `id`.
    func attachment(_ reference: String, of id: String) -> Data? {
        try? store.readAttachment(id: id, reference: reference)
    }

    /// The Notes, newest changed first: those carrying `tag`, or all.
    func notes(tagged tag: String?) -> [ListedNote] {
        _ = changes
        if let cached = listed[tag] { return cached }
        let notes = (try? tag.map { try store.notesTagged(tag: $0) } ?? store.notes()) ?? []
        listed[tag] = notes
        return notes
    }

    /// Sync wrote or deleted Note files: the lists show what is there now, and an open Note it
    /// Deleted closes.
    func syncDidChange() {
        for window in windows.allObjects { window.closeIfGone() }
        syncs += 1
        filesChanged()
    }

    /// Note files were written or Deleted: the lists and the Tags in use are read again.
    private func filesChanged() {
        listed = [:]
        used = nil
        changes += 1
    }
}
