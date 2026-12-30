import Foundation

@testable import penta

/// Polls `condition` until it holds or `timeout` seconds pass.
func pollUntil(_ timeout: TimeInterval, _ condition: () -> Bool) -> Bool {
    let deadline = Date(timeIntervalSinceNow: timeout)
    while !condition() {
        guard Date() < deadline else { return false }
        Thread.sleep(forTimeInterval: 0.05)
    }
    return true
}

/// What a Device holds: Context folders and Sync state in a folder of its own.
final class SyncDevice: @unchecked Sendable {
    let root = FileManager.default.temporaryDirectory.appending(path: "penta-device-\(UUID().uuidString)")
    let events = RecordedSyncEvents()

    init() throws { try FileManager.default.createDirectory(at: root, withIntermediateDirectories: true) }

    deinit { try? FileManager.default.removeItem(at: root) }

    var directories: SyncDirectories {
        SyncDirectories(root: root.appending(path: "Contexts").path(), state: root.appending(path: "State").path())
    }

    func write(_ path: String, _ text: String) throws { try write(path, Data(text.utf8)) }

    func write(_ path: String, _ data: Data) throws {
        let file = root.appending(path: "Contexts").appending(path: path)
        try FileManager.default.createDirectory(at: file.deletingLastPathComponent(), withIntermediateDirectories: true)
        try data.write(to: file)
    }

    func read(_ path: String) -> Data? { try? Data(contentsOf: root.appending(path: "Contexts").appending(path: path)) }

    func exists(_ path: String) -> Bool {
        FileManager.default.fileExists(atPath: root.appending(path: "Contexts").appending(path: path).path())
    }

    func remove(_ path: String) throws {
        try FileManager.default.removeItem(at: root.appending(path: "Contexts").appending(path: path))
    }

    func eventually(timeout: TimeInterval = 30, _ condition: () -> Bool) -> Bool { pollUntil(timeout, condition) }
}

/// Remembers what Sync reported, from the thread of its loop.
final class RecordedSyncEvents: SyncObserver, @unchecked Sendable {
    private let lock = NSLock()
    private var seen: [SyncStatus] = []
    var statuses: [SyncStatus] { lock.withLock { seen } }

    func changed(context: SyncContext, names: [String]) {}
    func progress(done: UInt32, total: UInt32) {}
    func status(status: SyncStatus) { lock.withLock { seen.append(status) } }
}

/// Remembers the refresh tokens Sync asked to keep.
final class RecordedTokens: TokenObserver, @unchecked Sendable {
    private let lock = NSLock()
    private var kept: [String] = []
    var tokens: [String] { lock.withLock { kept } }

    func refreshTokenRotated(token: String) { lock.withLock { kept.append(token) } }
}
