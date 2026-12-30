import Foundation

/// The app's executable doubles as the `penta` CLI (ADR-0043): run with one of
/// `commands` first, it works on the Device's Tasks and Cloud account and exits
/// without any window. Everything else, such as no arguments, `-UITesting…` or
/// Xcode's, starts the app.
enum CLIMode {
    private static let commands: Set<String> = ["tasks", "sync", "cloud", "help", "--help", "--version"]

    /// Whether the executable was started as the CLI; `arguments` as in `ProcessInfo`, program name first.
    static func isCLI(_ arguments: [String]) -> Bool {
        arguments.dropFirst().first.map(commands.contains) ?? false
    }

    /// Runs the CLI for `arguments` (program name first), prints its output and returns its exit code.
    static func run(_ arguments: [String], host: any CliHost = AppCliHost()) -> Int32 {
        let interrupt = endOnInterrupt()
        defer {
            interrupt.cancel()
            signal(SIGINT, SIG_DFL)
        }
        let output = runCli(args: Array(arguments.dropFirst()), host: host)
        FileHandle.standardOutput.write(output.stdout)
        FileHandle.standardError.write(output.stderr)
        return Int32(output.code)
    }

    /// Ctrl-C ends the process at once, as it would without a main loop, but first
    /// removes the files of transfers in flight so that none are left behind.
    private static func endOnInterrupt() -> any DispatchSourceSignal {
        // A handler that does nothing, not `SIG_IGN`: the source still sees the signal, and
        // a child such as the editor gets the default action back, where `SIG_IGN` is inherited.
        signal(SIGINT) { _ in }
        let source = DispatchSource.makeSignalSource(signal: SIGINT, queue: .global(qos: .userInteractive))
        source.setEventHandler {
            URLSessionSender.removeFilesInFlight()
            _exit(128 + SIGINT)
        }
        source.resume()
        return source
    }
}

/// The CLI's folders and account: those of the app, so both see the same Tasks and Connection.
final class AppCliHost: CliHost, Sendable {
    private let credentials: CloudCredentials

    init(credentials: CloudCredentials = .forLaunch()) { self.credentials = credentials }

    func tasksFolder() -> String { TasksModel.documentsFolder.path }

    func syncStateFolder() -> String {
        URL.applicationSupportDirectory.appending(path: "Sync", directoryHint: .isDirectory).path
    }

    /// Through the app's one sender, made on first use, so a command that sends nothing creates no session.
    func send(request: TransportRequest) throws(TransportError) -> TransportAnswer {
        try URLSessionSender.shared.send(request: request)
    }

    func readStdin() -> Data { FileHandle.standardInput.readDataToEndOfFile() }

    func loadAccount() -> CliAccount? {
        credentials.load().map { CliAccount(url: $0.url, user: $0.username, password: $0.password) }
    }

    func saveAccount(account: CliAccount) -> Bool {
        credentials.save(WebDAVAccount(url: account.url, username: account.user, password: account.password))
    }

    func clearAccount() { credentials.forget() }
}
