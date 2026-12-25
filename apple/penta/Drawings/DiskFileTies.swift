import Foundation

/// The Drawings tied to a Disk File, a `.excalidraw` file or Image File outside the app that
/// is kept in step with the Drawing on this Device (ADR-0040).
///
/// A tie is Device state, kept per Item ID in a folder of its own (never in
/// Documents, never in the Sync state): the security-scoped bookmark of the
/// file and the bytes at the last exchange. Reads and writes of the Disk File
/// are coordinated and security-scoped, so that files in other providers
/// (iCloud Drive, git clients) are touched safely.
struct DiskFileTies: Sendable {
    /// Holds one subfolder per tied Drawing.
    let directory: URL
    /// Draws the picture of a whole Drawing (its bytes) for the Image Files
    /// written; nil if there is nothing to draw. A port, so that tests need no GPU.
    let painter: @MainActor @Sendable (Data) -> RenderedImage?

    init(
        directory: URL,
        painter: @escaping @MainActor @Sendable (Data) -> RenderedImage? = {
            PNGExport.frame(ofDrawing: $0, scope: .scene).flatMap(PNGExport.draw)
        }
    ) {
        self.directory = directory
        self.painter = painter
    }

    /// What an exchange meant for the Drawing.
    enum Outcome: Equatable {
        /// Nothing for the app copy to take over (also: not tied, or the file is no Drawing).
        case unchanged
        /// The app copy must become these bytes.
        case app(Data)
        /// The Disk File (named so) is gone or unreachable; the tie was dropped.
        case ended(file: String)
    }

    func isTied(_ itemID: String) -> Bool {
        FileManager.default.fileExists(atPath: file("bookmark", of: itemID).path)
    }

    /// Ties the Drawing to `file`, which must be accessible now (just picked).
    /// The first exchange after it merges as without a base.
    func tie(_ itemID: String, to file: URL) throws {
        let bookmark = try ICloudGrant.bookmark(for: file)
        try? FileManager.default.removeItem(at: folder(of: itemID))
        try FileManager.default.createDirectory(at: folder(of: itemID), withIntermediateDirectories: true)
        try bookmark.write(to: self.file("bookmark", of: itemID), options: .atomic)
        try Data(file.lastPathComponent.utf8).write(to: self.file("name", of: itemID), options: .atomic)
    }

    /// The name of the Disk File (with extension), or nil if the Drawing is not tied.
    /// Kept apart from the bookmark, which can stop resolving.
    func fileName(of itemID: String) -> String? {
        guard isTied(itemID) else { return nil }
        return (try? Data(contentsOf: file("name", of: itemID))).flatMap { String(data: $0, encoding: .utf8) } ?? ""
    }

    /// Drops the ties of Drawings that are not in `itemIDs` any more (deleted
    /// here, by Sync, or in Files); their Disk Files are left as they are.
    func untie(exceptDrawings itemIDs: Set<String>) {
        for tied in (try? FileManager.default.contentsOfDirectory(atPath: directory.path)) ?? []
        where !itemIDs.contains(tied) {
            untie(tied)
        }
    }

    /// The Drawings tied to `file`.
    func itemIDs(tiedTo file: URL) -> [String] {
        let target = file.resolvingSymlinksInPath().path
        let tied = (try? FileManager.default.contentsOfDirectory(atPath: directory.path)) ?? []
        return tied.filter { itemID in
            guard let bookmark = try? Data(contentsOf: self.file("bookmark", of: itemID)),
                let grant = ICloudGrant.resolve(bookmark)
            else { return false }
            return grant.folder.resolvingSymlinksInPath().path == target
        }
    }

    /// Ends the tie of every Drawing but `itemID` to `file` (a file has one
    /// Drawing); those files are left as they are.
    func untieOthers(tiedTo file: URL, except itemID: String) {
        for other in itemIDs(tiedTo: file) where other != itemID { untie(other) }
    }

    /// Drops the tie; the Disk File is left as it is.
    func untie(_ itemID: String) {
        try? FileManager.default.removeItem(at: folder(of: itemID))
    }

    /// Exchanges the Drawing `app` with its Disk File as the core decides
    /// (`exchangeWithDiskFile`): writes the Disk File if it must change and
    /// keeps the bytes for the next exchange. An Image File is compared and
    /// merged by its Drawing only, so a picture alone never causes a write.
    @MainActor func exchange(_ itemID: String, app: Data) -> Outcome {
        guard let bookmark = try? Data(contentsOf: file("bookmark", of: itemID)) else { return .unchanged }
        let fileName = fileName(of: itemID) ?? ""
        guard let grant = ICloudGrant.resolve(bookmark) else {
            untie(itemID)
            return .ended(file: fileName)
        }
        if let renewed = grant.renewed { try? renewed.write(to: file("bookmark", of: itemID), options: .atomic) }
        let url = grant.folder
        let scoped = url.startAccessingSecurityScopedResource()
        defer { if scoped { url.stopAccessingSecurityScopedResource() } }

        // An Image File is read as the Drawing in it; anything else as it is.
        let disk = Self.read(url).map { ImageFiles.readDrawing($0) ?? $0 }
        let last = try? Data(contentsOf: file("exchanged", of: itemID))
        switch exchangeWithDiskFile(app: app, disk: disk, lastExchanged: last) {
        case .tieEnded:
            untie(itemID)
            return .ended(file: fileName)
        case .notADrawing:
            return .unchanged
        case .exchanged(let newApp, let newDisk, let lastExchanged):
            // A failed write leaves the last exchange as it was: the next exchange tries again.
            if let newDisk, !Self.write(contents(of: newDisk, for: url), to: url) { return .unchanged }
            try? lastExchanged.write(to: file("exchanged", of: itemID), options: .atomic)
            return newApp.map(Outcome.app) ?? .unchanged
        }
    }

    /// What to write to the Disk File `url` for the Drawing `drawing`: an Image File if
    /// its name says so, else the `.excalidraw` JSON as it is (a file is never renamed).
    @MainActor func contents(of drawing: Data, for url: URL) -> Data {
        isImageFile(file: url.lastPathComponent)
            ? ImageFiles.make(picture: painter(drawing), drawing: drawing) : drawing
    }

    /// The bytes of the file at `url` (accessible), or nil if there is none.
    static func read(_ url: URL) -> Data? {
        var data: Data?
        var error: NSError?
        NSFileCoordinator().coordinate(readingItemAt: url, options: [], error: &error) {
            data = try? Data(contentsOf: $0)
        }
        return data
    }

    /// Replaces the file at `url` (accessible) with `data`; whether that worked.
    static func write(_ data: Data, to url: URL) -> Bool {
        var written = false
        var error: NSError?
        NSFileCoordinator().coordinate(writingItemAt: url, options: .forReplacing, error: &error) {
            written = (try? data.write(to: $0, options: .atomic)) != nil
        }
        return written
    }

    private func folder(of itemID: String) -> URL {
        directory.appending(path: itemID, directoryHint: .isDirectory)
    }

    private func file(_ name: String, of itemID: String) -> URL {
        folder(of: itemID).appending(path: name, directoryHint: .notDirectory)
    }
}
