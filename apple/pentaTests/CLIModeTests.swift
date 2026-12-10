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
