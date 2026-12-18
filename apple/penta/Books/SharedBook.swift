import Foundation

/// A Book a Share sheet hands the extension: a PDF or EPUB File (Safari's PDF viewer, Files), or the
/// Address of a PDF the browser shows, downloaded. The extension hands it over to the app, which
/// Imports and opens it (`ShareHandoff`).
struct SharedBook {
    let handoff: ShareHandoff
    /// Downloads an Address to a temporary File.
    var download: @Sendable (URL) async throws -> URL = Self.liveDownload

    /// Hands over the Book in `items`. False if they hold none; throws if it couldn't be had.
    @MainActor func handOver(_ items: [NSExtensionItem]) async throws -> Bool {
        let providers = items.flatMap { $0.attachments ?? [] }
        if DroppedFiles.accepts(providers) {
            let dropped = DroppedFiles()
            defer { dropped.removeCopies() }
            guard let file = await dropped.receive(providers).first else { throw CocoaError(.fileReadUnknown) }
            try handoff.handOver(book: file)
            return true
        }
        guard let page = await SharedPage(items: items), page.isPDF, let address = URL(string: page.address) else {
            return false
        }
        let downloaded = try await download(address)
        defer { try? FileManager.default.removeItem(at: downloaded) }
        // A login page or an error, under a PDF's Address.
        let handle = try FileHandle(forReadingFrom: downloaded)
        let head = try handle.read(upToCount: 5)
        try handle.close()
        guard head == Data("%PDF-".utf8) else { throw CocoaError(.fileReadCorruptFile) }
        // The File's name is the Title of a PDF without one.
        let stem = address.deletingPathExtension().lastPathComponent
        let name = (stem.isEmpty || stem == "/" ? "Book" : stem) + ".pdf"
        let file = FileManager.default.temporaryDirectory.appending(path: UUID().uuidString)
            .appending(path: name)
        try FileManager.default.createDirectory(
            at: file.deletingLastPathComponent(), withIntermediateDirectories: true)
        try FileManager.default.moveItem(at: downloaded, to: file)
        try handoff.handOver(book: file)
        return true
    }

    /// Downloads with `URLSession` straight to disk, so a large PDF takes little of the extension's memory.
    static let liveDownload: @Sendable (URL) async throws -> URL = { url in
        let (file, response) = try await URLSession.shared.download(from: url)
        if let status = (response as? HTTPURLResponse)?.statusCode, !(200..<300).contains(status) {
            try? FileManager.default.removeItem(at: file)
            throw URLError(.badServerResponse)
        }
        return file
    }
}
