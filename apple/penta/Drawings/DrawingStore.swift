import Foundation

/// The Drawings on the device: `<name>.excalidraw` files in one folder (the
/// app's Documents folder, so that Files and Finder show them; ADR-0003). The
/// file name is the Drawing's name. All file I/O lives here; the core only
/// sees bytes.
///
/// Whatever the app derives from a Drawing (viewport, thumbnail) is cached
/// outside that folder, in one subfolder per Drawing (`cacheDirectory(for:)`),
/// so that it is neither shown in Files nor synced. A cache follows its Drawing
/// when that is renamed and goes when it is deleted; it is never copied.
///
/// A Drawing keeps its Item ID in its file (ADR-0019), so it survives renames,
/// and `list` gives every Drawing one.
struct DrawingStore: Sendable {
    let directory: URL
    /// Holds the caches of the Drawings in `directory` and nothing else:
    /// whatever in it belongs to no Drawing there is removed.
    let cacheDirectory: URL

    /// The Item IDs known in this launch, so that listing reads no file twice;
    /// the caches keep them for the next (`cachedItemID`). Shared by the copies
    /// of the store.
    private let readItemIDs = ReadItemIDs()

    /// The Drawings tied to a Disk File (ADR-0040).
    let diskFiles: DiskFileTies

    /// `diskFiles` is Device state that must outlive caches: the app passes
    /// one in Application Support; the default sits beside the caches' folder,
    /// for the temporary stores of tests.
    init(directory: URL, cacheDirectory: URL, diskFiles: DiskFileTies? = nil) {
        self.directory = directory
        self.cacheDirectory = cacheDirectory
        self.diskFiles =
            diskFiles
            ?? DiskFileTies(
                directory: cacheDirectory.deletingLastPathComponent()
                    .appending(path: "DiskFiles", directoryHint: .isDirectory))
    }

    /// A Drawing as listed in the Gallery.
    struct Entry: Equatable, Identifiable, Sendable {
        /// Nil for a file that is not a Drawing, which cannot hold one.
        let itemID: String?
        let name: String
        let modified: Date
        /// The Item ID, or the name of a file that has none.
        var id: String { itemID ?? name }
    }

    /// A name that is empty or would put the file somewhere else than in the
    /// store's folder.
    struct InvalidName: Error, Equatable { let name: String }

    /// A PNG that holds no Drawing.
    struct NoDrawing: Error, Equatable { let file: String }

    /// Another Drawing already has the name.
    struct NameTaken: Error, Equatable { let name: String }

    /// The Drawings, last modified first. Gives each Drawing that has no Item
    /// ID one (a Drawing dropped into the folder, or saved by excalidraw.com),
    /// and each of several Drawings with the same one but the oldest a new
    /// one (a copy made in Finder); that rewrites their files.
    func list() throws -> [Entry] {
        let files = try FileManager.default.contentsOfDirectory(
            at: directory, includingPropertiesForKeys: [.contentModificationDateKey, .isDirectoryKey],
            options: .skipsHiddenFiles)
        let names = drawingNames(files: files.map(\.lastPathComponent))
        var drawings = zip(files, names).compactMap { file, name -> (name: String, modified: Date, itemID: String?)? in
            guard let name else { return nil }
            let values = try? file.resourceValues(forKeys: [.contentModificationDateKey, .isDirectoryKey])
            guard values?.isDirectory != true else { return nil }
            let modified = values?.contentModificationDate ?? .distantPast
            return (name, modified, nil)
        }
        .sorted { ($0.modified, $0.name) < ($1.modified, $1.name) }

        for index in drawings.indices {
            drawings[index].itemID = readItemIDs.itemID(named: drawings[index].name, modified: drawings[index].modified)
            {
                readItemID(named: drawings[index].name, modified: drawings[index].modified)
            }
        }
        let claimed = claimItemIds(oldestFirst: drawings.map(\.itemID))
        for (index, itemID) in claimed.enumerated() {
            guard let itemID else { continue }
            if let modified = giveItemID(itemID, toDrawingNamed: drawings[index].name) {
                drawings[index].itemID = itemID
                drawings[index].modified = modified
                readItemIDs.remember(itemID, ofDrawingNamed: drawings[index].name, modified: modified)
                cacheItemID(itemID, ofDrawingNamed: drawings[index].name, modified: modified)
            } else {
                // Not a Drawing (or not writable): it has none; each listing tries again.
                drawings[index].itemID = nil
                readItemIDs.remember(nil, ofDrawingNamed: drawings[index].name, modified: drawings[index].modified)
            }
        }
        return
            drawings
            .map { Entry(itemID: $0.itemID, name: $0.name, modified: $0.modified) }
            .sorted { ($0.modified, $1.name) > ($1.modified, $0.name) }
    }

    /// The Item ID of the Drawing last modified at `modified`: the cached one, else the one in its
    /// file, which is read whole for it (many megabytes with images) and only this once.
    private func readItemID(named name: String, modified: Date) -> String? {
        if let cached = cachedItemID(named: name, modified: modified) { return cached }
        guard let bytes = try? open(name), let itemID = drawingItemId(bytes: bytes) else { return nil }
        cacheItemID(itemID, ofDrawingNamed: name, modified: modified)
        return itemID
    }

    /// The name of the Drawing with the Item ID `id` (an `Entry.id`), if there is one.
    func name(forItemID id: String) throws -> String? {
        try list().first { $0.id == id }?.name
    }

    /// Writes `itemID` into the Drawing's file and returns its new modification
    /// date, or nil if that cannot be done.
    private func giveItemID(_ itemID: String, toDrawingNamed name: String) -> Date? {
        guard let url = try? url(for: name), let bytes = try? Data(contentsOf: url),
            let stamped = try? drawingWithItemId(bytes: bytes, itemId: itemID),
            (try? stamped.write(to: url, options: .atomic)) != nil
        else { return nil }
        return try? url.resourceValues(forKeys: [.contentModificationDateKey]).contentModificationDate
    }

    /// Reports (one `()` per burst) that Drawings were added, removed or
    /// renamed in the folder, by this store or by anyone else, as Files and
    /// Finder do. Watches while the stream is being iterated.
    ///
    /// A file written in place, without its name changing, is not reported;
    /// whoever shows the Drawings lists them again when it comes to the front.
    func changes() -> AsyncStream<Void> { FolderChanges.stream(of: directory) }

    /// Makes a new Drawing named "Untitled <date time>" (made distinct if that
    /// name is taken) holding `contents`, and returns its name.
    func create(at date: Date = .now, in timeZone: TimeZone = .current, contents: Data) throws -> String {
        var calendar = Calendar(identifier: .gregorian)
        calendar.timeZone = timeZone
        let time = calendar.dateComponents([.year, .month, .day, .hour, .minute, .second], from: date)
        let name = untitledDrawingName(
            year: UInt32(time.year!), month: UInt32(time.month!), day: UInt32(time.day!),
            hour: UInt32(time.hour!), minute: UInt32(time.minute!), second: UInt32(time.second!))
        return try add(contents, named: name)
    }

    /// Makes a new Drawing holding `contents` named `name`, or "<name> 2",
    /// "<name> 3", … if that is taken, and returns the name. Never replaces
    /// another Drawing. It gets an Item ID if `contents` hold none.
    func add(_ contents: Data, named name: String) throws -> String {
        // A file that is no Drawing stays as it is.
        var contents = contents
        if drawingItemId(bytes: contents) == nil { contents = Self.withNewItemID(contents) }
        let name = try freeName(name.trimmingCharacters(in: .whitespacesAndNewlines))
        // Left by a Drawing of that name deleted in Files or Finder.
        try? FileManager.default.removeItem(at: cacheDirectory(for: name))
        try save(contents, as: name)
        return name
    }

    // MARK: Disk Files

    /// Makes the `.excalidraw` file or Image File at `url` (just picked, so
    /// accessible) a Drawing named after it, and returns the name. Throws
    /// `NoDrawing` for a PNG with no Drawing in it. With `tied` the Drawing is
    /// kept in step with the file from now on; otherwise it is a copy.
    @MainActor func addFile(at url: URL, tied: Bool) throws -> String {
        let scoped = url.startAccessingSecurityScopedResource()
        defer { if scoped { url.stopAccessingSecurityScopedResource() } }
        guard let raw = DiskFileTies.read(url) else { throw CocoaError(.fileReadCorruptFile) }
        guard let bytes = ImageFiles.readDrawing(raw), (try? Editor().load(bytes: bytes)) != nil else {
            if isImageFile(file: url.lastPathComponent) { throw NoDrawing(file: url.lastPathComponent) }
            throw CocoaError(.fileReadCorruptFile)
        }
        // The file of a Drawing opens that Drawing.
        if tied {
            for id in diskFiles.itemIDs(tiedTo: url) {
                if let existing = try name(forItemID: id) { return existing }
            }
        }
        // A copy of a Drawing here must not share its Item ID.
        var contents = bytes
        if let id = drawingItemId(bytes: bytes), try name(forItemID: id) != nil { contents = Self.withNewItemID(bytes) }
        let name = try add(contents, named: drawingNameFromFile(file: url.lastPathComponent))
        if tied, let id = drawingItemId(bytes: try open(name)) {
            try diskFiles.tie(id, to: url)
            // Gives the file its Item ID and merges what differs.
            _ = exchangeWithDiskFile(name)
        }
        return name
    }

    /// Writes the Drawing to `url` (just picked, so accessible; an existing
    /// file is replaced; an Image File if its name ends in `.png`), ties the
    /// Drawing to it instead of to any file it had (that one is left as it
    /// is), ends the tie of any other Drawing to it, and names the Drawing after the file, or the next free name if taken.
    /// Returns the Drawing's name.
    @MainActor func saveAs(_ name: String, to url: URL) throws -> String {
        let scoped = url.startAccessingSecurityScopedResource()
        defer { if scoped { url.stopAccessingSecurityScopedResource() } }
        let bytes = try open(name)
        guard let id = drawingItemId(bytes: bytes), DiskFileTies.write(diskFiles.contents(of: bytes, for: url), to: url)
        else {
            throw CocoaError(.fileWriteUnknown)
        }
        diskFiles.untieOthers(tiedTo: url, except: id)
        try diskFiles.tie(id, to: url)
        _ = exchangeWithDiskFile(name)  // records the exchange: file and Drawing are the same now
        let base = drawingNameFromFile(file: url.lastPathComponent)
        do { return try rename(name, to: base) } catch is NameTaken {
            return try rename(name, to: freeName(base))
        }
    }

    /// Exchanges the Drawing with its Disk File, if it has one, and takes over
    /// what the file changed: `.app` means the Drawing's file changed, `.ended`
    /// that the tie was lost.
    @MainActor @discardableResult
    func exchangeWithDiskFile(_ name: String) -> DiskFileTies.Outcome {
        guard let bytes = try? open(name), let id = drawingItemId(bytes: bytes), diskFiles.isTied(id) else {
            return .unchanged
        }
        let outcome = diskFiles.exchange(id, app: bytes)
        guard case .app(let merged) = outcome else { return outcome }
        return (try? save(merged, as: name)) != nil ? outcome : .unchanged
    }

    /// Drops the ties of Drawings that are gone from the folder.
    func dropTiesOfDeletedDrawings() {
        guard let listed = try? list() else { return }
        diskFiles.untie(exceptDrawings: Set(listed.compactMap(\.itemID)))
    }

    /// The bytes of the Drawing.
    func open(_ name: String) throws -> Data {
        try Data(contentsOf: url(for: name))
    }

    /// Writes the Drawing atomically: the file is whole with either the old
    /// or the new contents, whatever happens part-way.
    func save(_ contents: Data, as name: String) throws {
        try contents.write(to: url(for: name), options: .atomic)
    }

    /// Which file a Drawing was, by the identity and modification date it had
    /// when the app last read or wrote it. Writing a file atomically (as the
    /// store, Files and sync clients do) makes it another file, so a stamp
    /// that no longer matches means the Drawing was changed by someone else.
    struct FileStamp: Equatable {
        fileprivate let identity: any NSObjectProtocol
        let modified: Date

        static func == (a: Self, b: Self) -> Bool {
            a.identity.isEqual(b.identity) && a.modified == b.modified
        }
    }

    /// The stamp of the Drawing's file now, or nil if there is no such file.
    func stamp(of name: String) -> FileStamp? {
        guard let url = try? url(for: name) else { return nil }
        return Self.stamp(of: url)
    }

    /// The name of the Drawing whose file is the one `stamp` stamped, if it
    /// now has another name (renamed in Files or Finder); nil if there is
    /// none, which is also what a deleted Drawing looks like.
    func name(matching stamp: FileStamp) -> String? {
        let files =
            (try? FileManager.default.contentsOfDirectory(
                at: directory, includingPropertiesForKeys: nil, options: .skipsHiddenFiles)) ?? []
        return files.first { Self.stamp(of: $0) == stamp }
            .flatMap { drawingNames(files: [$0.lastPathComponent])[0] }
    }

    private static func stamp(of url: URL) -> FileStamp? {
        guard let values = try? url.resourceValues(forKeys: [.fileResourceIdentifierKey, .contentModificationDateKey]),
            let identity = values.fileResourceIdentifier, let modified = values.contentModificationDate
        else { return nil }
        return FileStamp(identity: identity, modified: modified)
    }

    /// Moves the caches of a Drawing that was renamed outside the app along
    /// with it. (`rename` does this for renames by the store.)
    func moveCaches(of name: String, to newName: String) {
        moveCache(of: name, to: newName)
    }

    /// Gives the Drawing another name and returns it (the given one without
    /// surrounding whitespace). Throws `NameTaken` rather than replace another
    /// Drawing; the same name, or only another case of it, is fine.
    func rename(_ name: String, to newName: String) throws -> String {
        let newName = newName.trimmingCharacters(in: .whitespacesAndNewlines)
        let source = try url(for: name)
        let target = try url(for: newName)
        guard FileManager.default.fileExists(atPath: source.path) else {
            throw CocoaError(.fileNoSuchFile)
        }
        guard newName != name else { return name }
        let others = names().filter { $0 != name }
        guard freeDrawingName(wanted: newName.precomposedStringWithCanonicalMapping, taken: others) == newName,
            !FileManager.default.fileExists(atPath: target.path) || Self.isSameFile(source, target)
        else { throw NameTaken(name: newName) }
        try Self.move(source, to: target)
        moveCache(of: name, to: newName)
        return newName
    }

    /// Copies the Drawing under a distinct name ("<name> copy", "<name> copy
    /// 2", …) and returns it. The copy is the newest Drawing and has an Item
    /// ID of its own.
    func duplicate(_ name: String) throws -> String {
        let contents = Self.withNewItemID(try open(name))
        return try add(contents, named: drawingCopyName(name: name))
    }

    private static func withNewItemID(_ contents: Data) -> Data {
        (try? drawingWithItemId(bytes: contents, itemId: newItemId())) ?? contents
    }

    /// `wanted`, or the first of "<wanted> 2", "<wanted> 3", … no Drawing has.
    private func freeName(_ wanted: String) throws -> String {
        let wanted = wanted.precomposedStringWithCanonicalMapping
        var taken = names()
        while true {
            let name = freeDrawingName(wanted: wanted, taken: taken)
            // The volume has the last word, so that no file is ever replaced: it holds folders too,
            // and may take names for one that the core tells apart.
            guard FileManager.default.fileExists(atPath: try url(for: name).path) else { return name }
            taken.append(name)
        }
    }

    /// The names of the Drawings, in no order. Accents are composed, as the core compares characters:
    /// `URL` writes "é" to the volume as two.
    private func names() -> [String] {
        let files = (try? FileManager.default.contentsOfDirectory(atPath: directory.path)) ?? []
        return drawingNames(files: files).compactMap { $0?.precomposedStringWithCanonicalMapping }
    }

    /// Removes the Drawing and its caches. There is no way back.
    /// Its Disk File, if any, is left as it is and no longer tied.
    func delete(_ name: String) throws {
        if let id = try? drawingItemId(bytes: open(name)) { diskFiles.untie(id) }
        try FileManager.default.removeItem(at: url(for: name))
        try? FileManager.default.removeItem(at: cacheDirectory(for: name))
    }

    /// Removes the caches of Drawings that are gone without the store's
    /// knowing (deleted or renamed in Files or Finder). Only frees disk space:
    /// a Drawing made under such a name later never picks up its caches anyway.
    func removeOrphanedCaches() {
        let folders = (try? FileManager.default.contentsOfDirectory(atPath: cacheDirectory.path)) ?? []
        for name in folders {
            let drawing = try? url(for: name)
            if drawing.map({ FileManager.default.fileExists(atPath: $0.path) }) != true {
                try? FileManager.default.removeItem(at: cacheDirectory(for: name))
            }
        }
    }

    /// Where the caches of the Drawing go. The folder may not exist.
    func cacheDirectory(for name: String) -> URL {
        cacheDirectory.appending(path: name, directoryHint: .isDirectory)
    }

    // MARK: Caches of what the file holds

    /// A cache file made of a Drawing's file carries the modification date of
    /// that file, and is current exactly when that is still the Drawing's date:
    /// whatever changes the file, here or in Files, makes it stale. Nil if there
    /// is none, or it is stale.
    private func currentCache(_ file: String, of name: String, modified: Date) -> Data? {
        let file = cacheDirectory(for: name).appending(path: file, directoryHint: .notDirectory)
        guard let stamp = try? file.resourceValues(forKeys: [.contentModificationDateKey]).contentModificationDate,
            abs(stamp.timeIntervalSince(modified)) < Self.stampTolerance
        else { return nil }
        return try? Data(contentsOf: file)
    }

    /// Caches `data`, made of the Drawing's file as of `modified`. Not a change of the Drawing.
    private func saveCurrentCache(_ data: Data, as file: String, of name: String, modified: Date) throws {
        try writeCache(data, named: file, for: name)
        // Between the two steps the file is merely stale, never wrong.
        try FileManager.default.setAttributes(
            [.modificationDate: modified],
            ofItemAtPath: cacheDirectory(for: name).appending(path: file, directoryHint: .notDirectory).path)
    }

    /// File dates are stored finer than this; it only absorbs rounding.
    private static let stampTolerance: TimeInterval = 0.001

    private static let itemIDFile = "item-id"

    private func cachedItemID(named name: String, modified: Date) -> String? {
        currentCache(Self.itemIDFile, of: name, modified: modified).map { String(decoding: $0, as: UTF8.self) }
    }

    /// Failing costs only reading the Drawing again.
    private func cacheItemID(_ itemID: String, ofDrawingNamed name: String, modified: Date) {
        try? saveCurrentCache(Data(itemID.utf8), as: Self.itemIDFile, of: name, modified: modified)
    }

    /// One file per appearance: each is made once and stays until the Drawing changes.
    /// "-2": earlier builds cached blank thumbnails of GPU work refused at launch.
    private static func thumbnailFile(dark: Bool) -> String { dark ? "thumbnail-dark-2.png" : "thumbnail-2.png" }

    /// The cached thumbnail (PNG) of the Drawing as it is listed in `entry`, in
    /// the light or dark `appearance` (ADR-0010), or nil if there is none or
    /// the Drawing changed since it was made.
    func thumbnail(for entry: Entry, dark: Bool = false) -> Data? {
        currentCache(Self.thumbnailFile(dark: dark), of: entry.name, modified: entry.modified)
    }

    /// Caches `png` as the thumbnail of the Drawing as it is listed in `entry`
    /// for the light or dark appearance; it is stale once the Drawing changes. Not a change of the Drawing.
    func saveThumbnail(_ png: Data, for entry: Entry, dark: Bool = false) throws {
        try saveCurrentCache(png, as: Self.thumbnailFile(dark: dark), of: entry.name, modified: entry.modified)
    }

    // MARK: Viewport

    private static let viewportFile = "viewport.json"

    /// The viewport (scroll and zoom) the Drawing was left at, or nil if none
    /// was cached or it cannot be read. It is the app's own state and not part
    /// of the Drawing, so it lives in the cache and never in the file.
    func viewport(for name: String) -> ViewportState? {
        let file = cacheDirectory(for: name).appending(path: Self.viewportFile, directoryHint: .notDirectory)
        guard (try? url(for: name)) != nil, let data = try? Data(contentsOf: file),
            let saved = try? JSONDecoder().decode(CachedViewport.self, from: data)
        else { return nil }
        return ViewportState(originX: saved.originX, originY: saved.originY, zoom: saved.zoom)
    }

    /// Caches `viewport` as the one to open the Drawing at. Not a change of
    /// the Drawing.
    func saveViewport(_ viewport: ViewportState, for name: String) throws {
        _ = try url(for: name)
        let saved = CachedViewport(originX: viewport.originX, originY: viewport.originY, zoom: viewport.zoom)
        try writeCache(JSONEncoder().encode(saved), named: Self.viewportFile, for: name)
    }

    /// The cache file's own format, so that it does not change with the
    /// generated type.
    private struct CachedViewport: Codable {
        let originX: Double
        let originY: Double
        let zoom: Double
    }

    private func writeCache(_ data: Data, named file: String, for name: String) throws {
        let folder = cacheDirectory(for: name)
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        try data.write(to: folder.appending(path: file, directoryHint: .notDirectory), options: .atomic)
    }

    /// Caches can be made again, so a failure here costs nothing but time.
    /// Caches already under `newName` (of a Drawing deleted in Files or
    /// Finder) are dropped, also when the Drawing has none to move.
    private func moveCache(of name: String, to newName: String) {
        let source = cacheDirectory(for: name)
        let target = cacheDirectory(for: newName)
        if !Self.isSameFile(source, target) { try? FileManager.default.removeItem(at: target) }
        guard FileManager.default.fileExists(atPath: source.path) else { return }
        do { try Self.move(source, to: target) } catch { try? FileManager.default.removeItem(at: source) }
    }

    /// Moves, also when the two names differ only in case on a volume that
    /// ignores case, where they are the same item.
    private static func move(_ source: URL, to target: URL) throws {
        guard isSameFile(source, target) else {
            return try FileManager.default.moveItem(at: source, to: target)
        }
        let aside = source.deletingLastPathComponent().appending(path: UUID().uuidString)
        try FileManager.default.moveItem(at: source, to: aside)
        try FileManager.default.moveItem(at: aside, to: target)
    }

    private static func isSameFile(_ a: URL, _ b: URL) -> Bool {
        let keys: Set<URLResourceKey> = [.fileResourceIdentifierKey]
        guard let idA = try? a.resourceValues(forKeys: keys).fileResourceIdentifier,
            let idB = try? b.resourceValues(forKeys: keys).fileResourceIdentifier
        else { return false }
        return idA.isEqual(idB)
    }

    /// The Image File of the whole Drawing, for share and Save a Copy…; nil if it
    /// cannot be read. Like a thumbnail, only the GPU step is on the main thread:
    /// reading, loading, encoding and embedding are not.
    nonisolated func imageFile(for name: String) async -> Data? {
        guard let bytes = try? open(name) else { return nil }
        var picture: RenderedImage?
        if let frame = PNGExport.frame(ofDrawing: bytes, scope: .scene) {
            picture = await MainActor.run { PNGExport.draw(frame) }
        }
        return ImageFiles.make(picture: picture, drawing: bytes)
    }

    private func url(for name: String) throws -> URL {
        guard let file = drawingFileName(name: name) else { throw InvalidName(name: name) }
        return directory.appending(path: file, directoryHint: .notDirectory)
    }
}

/// The Item IDs found in the Drawings' files, by name, valid while the file's
/// modification date is the one it was read at.
private final class ReadItemIDs: @unchecked Sendable {
    private let lock = NSLock()
    private var known: [String: (modified: Date, itemID: String?)] = [:]

    /// The remembered Item ID of the Drawing, or what `read` finds (and remembers).
    func itemID(named name: String, modified: Date, read: () -> String?) -> String? {
        lock.lock()
        let remembered = known[name]
        lock.unlock()
        if let remembered, remembered.modified == modified { return remembered.itemID }
        let itemID = read()
        remember(itemID, ofDrawingNamed: name, modified: modified)
        return itemID
    }

    func remember(_ itemID: String?, ofDrawingNamed name: String, modified: Date) {
        lock.lock()
        known[name] = (modified, itemID)
        lock.unlock()
    }
}
