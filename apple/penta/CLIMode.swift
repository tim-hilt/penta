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
    /// Reads stdin to its end unless it is a terminal.
    static func run(_ arguments: [String], host: any CliHost = AppCliHost()) -> Int32 {
        let stdin = isatty(STDIN_FILENO) == 1 ? Data() : FileHandle.standardInput.readDataToEndOfFile()
        let output = runCli(args: Array(arguments.dropFirst()), stdin: stdin, host: host)
        FileHandle.standardOutput.write(Data(output.stdout))
        FileHandle.standardError.write(Data(output.stderr))
        return Int32(output.code)
    }
}

/// The CLI's folders and account: those of the app, so both see the same Tasks and Connection.
final class AppCliHost: CliHost, Sendable {
    private let credentials = CloudCredentials.forLaunch()

    func tasksFolder() -> String { TasksModel.documentsFolder.path }

    func syncStateFolder() -> String {
        URL.applicationSupportDirectory.appending(path: "Sync", directoryHint: .isDirectory).path
    }

    func loadAccount() -> CliAccount? {
        credentials.load().map { CliAccount(url: $0.url, user: $0.username, password: $0.password) }
    }

    func saveAccount(account: CliAccount) -> Bool {
        credentials.save(WebDAVAccount(url: account.url, username: account.user, password: account.password))
    }

    func clearAccount() { credentials.forget() }
}
