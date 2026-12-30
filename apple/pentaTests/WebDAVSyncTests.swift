#if os(macOS)
    import Foundation
    import Testing

    @testable import penta

    /// Connecting and Syncing through `URLSessionSender` against `rclone serve
    /// webdav` over https, with a certificate signed by the test root (handed to
    /// the sender as `trusting`). Skipped without rclone, like the core's tests.
    @Suite struct WebDAVSyncTests {
        private static let rclone = ["/opt/homebrew/bin/rclone", "/usr/local/bin/rclone"].first {
            FileManager.default.isExecutableFile(atPath: $0)
        }

        /// A Note file Sync accepts: front matter with an `id`.
        private func note(_ id: String) -> String {
            "---\nid: \(id)\ntitle: Test\nupdated: 2026-01-01T00:00:00Z\n---\nBody\n"
        }

        private func sender() throws -> URLSessionSender {
            URLSessionSender(trusting: [try TLSServer.root()])
        }

        @Test(.enabled(if: rclone != nil)) func connectingCreatesTheFoldersInsideTheUrl() throws {
            let server = try RcloneServer()

            try connectWebdav(
                url: server.url, username: RcloneServer.user, password: RcloneServer.password, transport: sender())

            #expect(try server.listing().contains("penta"))
            #expect(try server.listing("penta").contains("Notes"))
            #expect(try server.listing() == ["penta"])
        }

        @Test(.enabled(if: rclone != nil)) func wrongCredentialsAreToldApart() throws {
            let server = try RcloneServer()

            #expect(throws: ConnectError.WrongCredentials) {
                try connectWebdav(url: server.url, username: RcloneServer.user, password: "wrong", transport: sender())
            }
        }

        @Test(.enabled(if: rclone != nil)) func anUnreachableServerIsUnreachable() throws {
            let server = try RcloneServer()
            let url = server.url
            server.stop()

            #expect(throws: ConnectError.Unreachable) {
                try connectWebdav(
                    url: url, username: RcloneServer.user, password: RcloneServer.password, transport: sender())
            }
        }

        @Test(.enabled(if: rclone != nil)) func anUntrustedCertificateIsUnreachableAndNothingIsSent() throws {
            let server = try RcloneServer()

            #expect(throws: ConnectError.Unreachable) {
                try connectWebdav(
                    url: server.url, username: RcloneServer.user, password: RcloneServer.password,
                    transport: URLSessionSender())
            }
            #expect(try server.listing().isEmpty)
        }

        @Test(.enabled(if: rclone != nil)) func anHttpUrlIsRefusedBeforeAnyRequest() throws {
            #expect(throws: ConnectError.NotHttps) {
                try connectWebdav(
                    url: "http://127.0.0.1:1", username: "u", password: "p", transport: sender())
            }
        }

        @Test(.enabled(if: rclone != nil)) func syncWorksBothWaysAndStaysInsideItsFolder() throws {
            let server = try RcloneServer()
            try connectWebdav(
                url: server.url, username: RcloneServer.user, password: RcloneServer.password, transport: sender())
            try server.write("penta/Notes/from-cloud.md", note("aaaaaaaaaaaa"))
            let device = try Device()
            try device.write("Notes/from-device.md", note("bbbbbbbbbbbb"))

            let sync = try device.startSync(server, transport: sender())

            #expect(device.eventually { device.exists("Notes/from-cloud.md") })
            #expect(server.eventually { server.exists("penta/Notes/from-device.md") })
            #expect(device.events.statuses.last != .accessLost)
            #expect(try server.listing() == ["penta"])
            withExtendedLifetime(sync) {}
        }

        @Test(.enabled(if: rclone != nil)) func rejectedCredentialsLoseAccessUntilReconnected() throws {
            let server = try RcloneServer()
            try connectWebdav(
                url: server.url, username: RcloneServer.user, password: RcloneServer.password, transport: sender())
            let device = try Device()

            let sync = try device.startSync(server, password: "wrong", transport: sender())
            #expect(device.eventually { device.events.statuses.contains(.accessLost) })

            try sync.reconnectWebdav(
                url: server.url, username: RcloneServer.user, password: RcloneServer.password, transport: sender())
            try device.write("Notes/after.md", note("cccccccccccc"))
            sync.localChange()
            #expect(server.eventually { server.exists("penta/Notes/after.md") })
        }

        @Test(.enabled(if: rclone != nil)) func disconnectingDuringATransferIsPrompt() throws {
            let server = try RcloneServer()
            try connectWebdav(
                url: server.url, username: RcloneServer.user, password: RcloneServer.password, transport: sender())
            try server.write("penta/Books/large.epub", Data(count: 300 << 20))
            let device = try Device()

            var sync: CloudSync? = try device.startSync(server, transport: sender())
            #expect(device.eventually { device.events.statuses.contains(.syncing) })
            let started = ContinuousClock.now
            sync = nil

            #expect(ContinuousClock.now - started < .seconds(10))
            _ = sync
        }
    }

    /// An `rclone serve webdav` over https on the loopback, with a folder to serve.
    final class RcloneServer: @unchecked Sendable {
        static let user = "penta", password = "s3cret"
        let root = FileManager.default.temporaryDirectory.appending(path: "penta-rclone-\(UUID().uuidString)")
        private let process = Process()
        private(set) var url = ""

        init() throws {
            try FileManager.default.createDirectory(at: root, withIntermediateDirectories: true)
            let tls = TLSServer.fixtures
            process.executableURL = URL(
                fileURLWithPath: ["/opt/homebrew/bin/rclone", "/usr/local/bin/rclone"].first {
                    FileManager.default.isExecutableFile(atPath: $0)
                }!)
            process.arguments = [
                "serve", "webdav", root.path(), "--addr", "127.0.0.1:0", "--user", Self.user, "--pass", Self.password,
                "--cert", tls.appending(path: "server.pem").path(), "--key", tls.appending(path: "server.key").path(),
            ]
            let log = Pipe()
            process.standardError = log
            process.standardOutput = FileHandle.nullDevice
            try process.run()
            url = try Self.announcedURL(log.fileHandleForReading, process: process)
        }

        deinit {
            stop()
            try? FileManager.default.removeItem(at: root)
        }

        func stop() {
            if process.isRunning {
                process.terminate()
                process.waitUntilExit()
            }
        }

        /// Reads "started on [https://127.0.0.1:PORT/]" from rclone's log, then keeps draining it.
        private static func announcedURL(_ log: FileHandle, process: Process) throws -> String {
            let found = DispatchSemaphore(value: 0)
            let result = LockedBox<String>()
            log.readabilityHandler = { handle in
                let text = String(decoding: handle.availableData, as: UTF8.self)
                result.append(text)
                if text.contains("started on [") { found.signal() }
            }
            guard found.wait(timeout: .now() + 10) == .success else {
                throw RcloneError.didNotStart(result.text)
            }
            let text = result.text
            let start = try #require(text.range(of: "started on [")?.upperBound)
            let end = try #require(text[start...].firstIndex(of: "]"))
            return String(text[start..<end]).trimmingCharacters(in: CharacterSet(charactersIn: "/"))
        }

        func listing(_ path: String = "") throws -> [String] {
            try FileManager.default.contentsOfDirectory(atPath: root.appending(path: path).path()).sorted()
        }

        func exists(_ path: String) -> Bool {
            FileManager.default.fileExists(atPath: root.appending(path: path).path())
        }

        func write(_ path: String, _ text: String) throws { try write(path, Data(text.utf8)) }

        func write(_ path: String, _ data: Data) throws {
            let file = root.appending(path: path)
            try FileManager.default.createDirectory(
                at: file.deletingLastPathComponent(), withIntermediateDirectories: true)
            try data.write(to: file)
        }

        func eventually(timeout: TimeInterval = 30, _ condition: () -> Bool) -> Bool {
            poll(timeout, condition)
        }
    }

    enum RcloneError: Error { case didNotStart(String) }

    private func poll(_ timeout: TimeInterval, _ condition: () -> Bool) -> Bool {
        let deadline = Date(timeIntervalSinceNow: timeout)
        while !condition() {
            guard Date() < deadline else { return false }
            Thread.sleep(forTimeInterval: 0.05)
        }
        return true
    }

    /// What a Device holds: Context folders and Sync state in a folder of its own.
    final class Device: @unchecked Sendable {
        let root = FileManager.default.temporaryDirectory.appending(path: "penta-device-\(UUID().uuidString)")
        let events = SyncEvents()

        init() throws { try FileManager.default.createDirectory(at: root, withIntermediateDirectories: true) }

        deinit { try? FileManager.default.removeItem(at: root) }

        func write(_ path: String, _ text: String) throws {
            let file = root.appending(path: "Contexts").appending(path: path)
            try FileManager.default.createDirectory(
                at: file.deletingLastPathComponent(), withIntermediateDirectories: true)
            try Data(text.utf8).write(to: file)
        }

        func exists(_ path: String) -> Bool {
            FileManager.default.fileExists(atPath: root.appending(path: "Contexts").appending(path: path).path())
        }

        func eventually(timeout: TimeInterval = 30, _ condition: () -> Bool) -> Bool { poll(timeout, condition) }

        func startSync(
            _ server: RcloneServer, password: String = RcloneServer.password, transport: HttpTransport
        ) throws -> CloudSync {
            try CloudSync.startWebdav(
                url: server.url, username: RcloneServer.user, password: password,
                directories: SyncDirectories(
                    root: root.appending(path: "Contexts").path(), state: root.appending(path: "State").path()),
                transport: transport, observer: events)
        }
    }

    /// Remembers what Sync reported, from the thread of its loop.
    final class SyncEvents: SyncObserver, @unchecked Sendable {
        private let lock = NSLock()
        private var seen: [SyncStatus] = []
        var statuses: [SyncStatus] { lock.withLock { seen } }

        func changed(context: SyncContext, names: [String]) {}
        func progress(done: UInt32, total: UInt32) {}
        func status(status: SyncStatus) { lock.withLock { seen.append(status) } }
    }

    private final class LockedBox<Value: RangeReplaceableCollection>: @unchecked Sendable
    where Value.Element == Character {
        private let lock = NSLock()
        private var value = Value()
        var text: String { lock.withLock { String(value) } }
        func append(_ more: String) { lock.withLock { value.append(contentsOf: more) } }
    }
#endif
