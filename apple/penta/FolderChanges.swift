import Foundation

/// Watching a folder for files that come, go or are renamed in it.
enum FolderChanges {
    /// Yields (one `()` per burst) whenever an entry of `directory` is added, removed or renamed,
    /// by this app or anyone else. Watches while the stream is being iterated; ends at once if the
    /// folder can't be watched.
    ///
    /// A file written in place, keeping its name, is not reported: writers replace files by renaming.
    static func stream(of directory: URL) -> AsyncStream<Void> {
        AsyncStream(bufferingPolicy: .bufferingNewest(1)) { continuation in
            let descriptor = Darwin.open(directory.path, O_EVTONLY)
            guard descriptor >= 0 else { return continuation.finish() }
            let source = DispatchSource.makeFileSystemObjectSource(
                fileDescriptor: descriptor, eventMask: [.write, .rename, .delete, .link],
                queue: .global(qos: .utility))
            source.setEventHandler { continuation.yield() }
            source.setCancelHandler { close(descriptor) }
            continuation.onTermination = { _ in source.cancel() }
            source.resume()
        }
    }
}
