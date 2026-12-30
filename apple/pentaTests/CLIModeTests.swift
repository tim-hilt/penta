import Foundation
import Testing

@testable import penta

/// Which launches run the CLI and which start the app.
@Suite struct CLIModeTests {
    @Test(arguments: ["tasks", "sync", "cloud", "help", "--help", "--version"])
    func aSubcommandRunsTheCLI(command: String) {
        #expect(CLIMode.isCLI(["penta", command, "list"]))
    }

    @Test(arguments: [
        ["penta"],
        ["penta", "-UITestingOpenTasks"],
        ["penta", "-NSDocumentRevisionsDebugMode", "YES"],
        ["penta", "-psn_0_12345"],
        ["penta", "list", "tasks"],
    ])
    func everythingElseStartsTheApp(arguments: [String]) {
        #expect(!CLIMode.isCLI(arguments))
    }
}

/// The CLI's Cloud commands, run through the app's `runCli` with the app's sender.
@Suite struct CLIModeSyncTests {
    /// A CLI host in a folder of its own that counts how often it sends.
    private final class Host: CliHost, @unchecked Sendable {
        let root = FileManager.default.temporaryDirectory.appending(path: "penta-cli-\(UUID().uuidString)")
        let sender: any HttpTransport
        var input = Data()
        private let lock = NSLock()
        private var account: CliAccount?
        private var sent = 0

        init(sender: any HttpTransport = URLSessionSender()) { self.sender = sender }
        deinit { try? FileManager.default.removeItem(at: root) }

        var sends: Int { lock.withLock { sent } }
        func send(request: TransportRequest) throws(TransportError) -> TransportAnswer {
            lock.withLock { sent += 1 }
            return try sender.send(request: request)
        }
        func tasksFolder() -> String { root.appending(path: "Tasks").path() }
        func syncStateFolder() -> String { root.appending(path: "Sync").path() }
        func readStdin() -> Data { input }
        func loadAccount() -> CliAccount? { lock.withLock { account } }
        func saveAccount(account: CliAccount) -> Bool {
            lock.withLock { self.account = account }
            return true
        }
        func clearAccount() { lock.withLock { account = nil } }

        func run(_ words: String..., stdin: String = "") -> (code: UInt8, out: String, err: String) {
            input = Data(stdin.utf8)
            let output = runCli(args: words, host: self)
            return (
                output.code, String(decoding: output.stdout, as: UTF8.self),
                String(decoding: output.stderr, as: UTF8.self)
            )
        }
    }

    @Test func theAppSendsForTheCLIThroughItsSenderWithItsRules() {
        let request = TransportRequest(
            method: "GET", url: "http://dav.example.com/", headers: [], body: Data(), followRedirects: false)

        #expect(throws: TransportError.refused(reason: "http://dav.example.com/ is not an https URL")) {
            try AppCliHost().send(request: request)
        }
    }

    @Test func aCommandThatDoesNotSyncSendsNothing() {
        let host = Host()

        #expect(host.run("tasks", "new", "Buy milk").code == 0)
        #expect(host.run("tasks", "list").out.contains("Buy milk"))
        #expect(host.sends == 0)
    }

    #if os(macOS)
        private func connect(_ host: Host, _ server: RcloneServer, password: String = RcloneServer.password)
            -> (code: UInt8, out: String, err: String)
        {
            host.run(
                "cloud", "connect", "--provider", "webdav", "--url", server.url, "--user", RcloneServer.user,
                "--password-stdin", stdin: password + "\n")
        }

        private func trusting() throws -> URLSessionSender { URLSessionSender(trusting: [try TLSServer.root()]) }

        @Test(.enabled(if: WebDAVSyncTests.rclone != nil)) func connectSyncAndTheSyncAfterAChangeReachTheServer() throws
        {
            let server = try RcloneServer()
            let host = Host(sender: try trusting())

            let connected = connect(host, server)
            #expect((connected.code, connected.err) == (0, ""))
            #expect(connected.out.hasPrefix("Connected to"))
            #expect(try server.listing("penta").contains("Tasks"))

            let added = host.run("tasks", "new", "Buy milk")
            #expect((added.code, added.err) == (0, ""))
            #expect(try !server.listing("penta/Tasks").isEmpty)

            let synced = host.run("sync", "--json")
            #expect(synced.code == 0)
            #expect(synced.out == "{\"changed\":0}\n")
        }

        @Test(.enabled(if: WebDAVSyncTests.rclone != nil)) func wrongCredentialsAndAnUnreachableServerAreToldApart()
            throws
        {
            let server = try RcloneServer()
            let host = Host(sender: try trusting())

            let wrong = connect(host, server, password: "wrong")
            #expect((wrong.code, wrong.err) == (1, "penta: Wrong username or password\n"))
            #expect(host.loadAccount() == nil)

            server.stop()
            let gone = connect(host, server)
            #expect(gone.code == 1)
            #expect(gone.err == "penta: Server not reachable, or its certificate is not trusted\n")
        }
    #endif
}
