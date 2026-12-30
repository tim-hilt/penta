import Foundation
import Observation

/// The Drawings of a `DrawingStore`, for every Window: the list, its thumbnails, Sync status and the
/// watching of the folder. Made once for the app. What a Window shows of them (the open Drawing, the
/// file picker, what went wrong) is in its `DrawingsWindow`.
@MainActor @Observable
final class DrawingsModel {
    /// The Drawings, last modified first.
    private(set) var drawings: [DrawingStore.Entry] = []

    /// What Cloud Backing is doing, as it tells (`ContentView` passes it on).
    var syncProgress: SyncProgress?
    var syncStatus: SyncStatus?

    /// "Syncing 3 of 40 Items" while Items of any Context transfer.
    var syncText: String? {
        syncProgress.map { String(localized: "Syncing \($0.done) of \($0.total) Items") }
    }

    /// Whether the Gallery shows its warning icon: Sync is blocked because
    /// access was lost or the cloud is full.
    var showsSyncWarning: Bool { syncStatus == .accessLost || syncStatus == .full }

    /// The pictures of the Drawings for their cards.
    @ObservationIgnored let thumbnails: Thumbnails

    @ObservationIgnored private let store: DrawingStore
    @ObservationIgnored private var watching: Task<Void, Never>?
    /// The Drawings open in a Window, which Sync and exports must reach.
    @ObservationIgnored private var opened: [WeakDrawing] = []

    private struct WeakDrawing { weak var drawing: OpenDrawing? }

    /// The Drawings left whose changes could not be saved (the disk is full), which only these hold.
    @ObservationIgnored private var unsaved: [OpenDrawing] = []

    /// Called when a Drawing changed on this Device (made, saved, renamed,
    /// deleted here or outside the app), so that Cloud Backing can Sync.
    @ObservationIgnored var onLocalChange: (() -> Void)?

    /// Also clears out the caches of Drawings deleted in Files or Finder
    /// since the last launch.
    init(store: DrawingStore) {
        self.store = store
        thumbnails = Thumbnails(store: store)
        store.removeOrphanedCaches()
        store.dropTiesOfDeletedDrawings()
        reload()
    }

    /// Where Sync remembers what it Synced: in Application Support, not in the
    /// Drawings folder. Nil for the temporary stores of tests, which never Sync.
    var syncStateDirectory: URL? {
        store.directory == DrawingStore.documentsFolder
            ? .applicationSupportDirectory.appending(path: "Sync", directoryHint: .isDirectory) : nil
    }

    /// The folder the Drawings are in.
    var directory: URL { store.directory }

    /// Whether the Drawing has a Disk File on this Device (its card shows a badge).
    /// One stat; the Disk File itself is not read.
    func hasDiskFile(_ entry: DrawingStore.Entry) -> Bool {
        entry.itemID.map(store.diskFiles.isTied) ?? false
    }

    func reload() {
        let left = unsaved
        unsaved = []
        unsaved += left.filter { !letGo($0) }
        let listed = (try? store.list()) ?? []
        if listed != drawings {
            drawings = listed
            onLocalChange?()
        }
    }

    /// Sync wrote or deleted the files of these Drawings: lists again (the
    /// thumbnails of changed ones follow their new modification dates) and
    /// clears the caches of Drawings that are gone.
    func syncDidChange(_ names: [String]) {
        for drawing in openDrawings { drawing.syncDidChange(names) }
        store.removeOrphanedCaches()
        store.dropTiesOfDeletedDrawings()
        reload()
    }

    /// Lists the Drawings now and again whenever they are added, removed or renamed outside the app
    /// (Files, Finder): the folder is the single source of truth. Watches for the life of the model;
    /// asking again, as every Window does when it shows, changes nothing.
    func startWatching() {
        guard watching == nil else { return }
        let changes = store.changes()
        reload()  // after the watching starts, so that no change falls in between
        watching = Task { [weak self] in
            for await _ in changes { self?.reload() }
        }
    }

    // MARK: Changes. These throw; the Window that asked tells its user.

    /// The name of the Drawing with the Item ID `id` (an `Entry.id`), if there is one.
    func name(forItemID id: String) -> String? { try? store.name(forItemID: id) }

    /// Opens the Drawing `name`, for a Window to show; one left with changes that could not be saved has them still.
    func open(name: String) throws -> OpenDrawing {
        if let index = unsaved.firstIndex(where: { $0.name == name }) { return unsaved.remove(at: index) }
        let drawing = try OpenDrawing(name: name, store: store)
        drawing.onSaved = { [weak self] in self?.onLocalChange?() }
        opened.append(WeakDrawing(drawing: drawing))
        return drawing
    }

    /// Makes a new empty Drawing, named `name` unless that is blank or cannot be a name, and opens it.
    func create(named name: String) throws -> OpenDrawing {
        let contents = Editor().save()
        let named = name.isEmpty ? nil : try? store.add(contents, named: name)
        let name = try named ?? store.create(contents: contents)
        onLocalChange?()
        return try open(name: name)
    }

    /// Makes the `.excalidraw` file or Image File at `url` a Drawing named after it, and returns the
    /// name. `tied` keeps it in step with the file from then on (ADR-0040); otherwise it is a copy.
    func addFile(at url: URL, tied: Bool) throws -> String {
        let name = try store.addFile(at: url, tied: tied)
        reload()
        return name
    }

    /// Renames a Drawing; a Window that has it open follows at once, before it saves under the old name.
    func rename(_ name: String, to newName: String) throws {
        _ = try store.rename(name, to: newName)
        for drawing in openDrawings where drawing.name == name { drawing.syncWithFile() }
        reload()
    }

    func duplicate(_ name: String) throws {
        _ = try store.duplicate(name)
        reload()
    }

    /// Deletes a Drawing for good; the caller confirms with the user first. A Window that has it open closes it.
    func delete(_ name: String) throws {
        try store.delete(name)
        for drawing in openDrawings where drawing.name == name { drawing.syncWithFile() }
        reload()
    }

    /// Saves the Drawing and lists the Drawings again; it is no longer open. False if its changes could
    /// not be saved: they are kept, and saved with a later `reload`.
    func close(_ drawing: OpenDrawing) -> Bool {
        let isSaved = letGo(drawing)
        if !isSaved { unsaved.append(drawing) }
        reload()
        return isSaved
    }

    /// Saves the Drawing, which no Window shows, and forgets it; whether it was saved.
    private func letGo(_ drawing: OpenDrawing) -> Bool {
        guard drawing.close() else { return false }
        opened.removeAll { $0.drawing == nil || $0.drawing === drawing }
        return true
    }

    /// The Image File of the whole Drawing, for share and Save a Copy…, made without opening it. A
    /// Drawing open in a Window is saved first. Nil if it cannot be made.
    func imageFile(named name: String) async -> Data? {
        for drawing in openDrawings where drawing.name == name { drawing.saveNow() }
        return await store.imageFile(for: name)
    }

    private var openDrawings: [OpenDrawing] {
        opened.compactMap(\.drawing)
    }
}
