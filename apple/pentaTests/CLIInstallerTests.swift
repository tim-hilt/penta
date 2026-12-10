import Foundation
import Testing

@testable import penta

/// Linking the executable into a `PATH` folder as `penta`.
@Suite struct CLIInstallerTests {
    private let root = FileManager.default.temporaryDirectory.appending(path: "penta.install.\(UUID().uuidString)")

    private func folder(_ name: String) throws -> URL {
        let url = root.appending(path: name, directoryHint: .isDirectory)
        try FileManager.default.createDirectory(at: url, withIntermediateDirectories: true)
        return url
    }

    /// The app's executable, at `Contents/MacOS` of the bundle `app`.
    private func executable(in app: String = "Penta.app") throws -> URL {
        let url = try folder("\(app)/Contents/MacOS").appending(path: "Penta")
        try Data().write(to: url)
        return url
    }

    @Test func linksIntoTheFirstWritableFolder() throws {
        let first = try folder("first")
        let second = try folder("second")
        let outcome = CLIInstaller(folders: [first, second]).install(executable: try executable())
        let link = first.appending(path: "penta")
        #expect(outcome == .linked(link))
        #expect(try FileManager.default.destinationOfSymbolicLink(atPath: link.path) == (try executable()).path)
    }

    @Test func skipsAFolderThatIsNotThere() throws {
        let there = try folder("there")
        let outcome = CLIInstaller(folders: [root.appending(path: "missing"), there])
            .install(executable: try executable())
        #expect(outcome == .linked(there.appending(path: "penta")))
    }

    @Test func installingAgainReplacesTheOldLink() throws {
        let bin = try folder("bin")
        let installer = CLIInstaller(folders: [bin])
        _ = installer.install(executable: try executable())
        let moved = try executable(in: "Moved/Penta.app")
        #expect(installer.install(executable: moved) == .linked(bin.appending(path: "penta")))
        #expect(
            try FileManager.default.destinationOfSymbolicLink(atPath: bin.appending(path: "penta").path) == moved.path)
    }

    @Test func doesNotOverwriteAnotherProgram() throws {
        let bin = try folder("bin")
        try Data("other".utf8).write(to: bin.appending(path: "penta"))
        guard case .failed(let reason) = CLIInstaller(folders: [bin]).install(executable: try executable()) else {
            Issue.record("expected a failure")
            return
        }
        #expect(reason.contains(bin.appending(path: "penta").path))
    }

    @Test func doesNotReplaceALinkToAnotherProgram() throws {
        let bin = try folder("bin")
        let link = bin.appending(path: "penta")
        let standalone = try folder("standalone").appending(path: "penta")
        try FileManager.default.createSymbolicLink(at: link, withDestinationURL: standalone)
        guard case .failed(let reason) = CLIInstaller(folders: [bin]).install(executable: try executable()) else {
            Issue.record("expected a failure")
            return
        }
        #expect(reason.contains(link.path))
        #expect(try FileManager.default.destinationOfSymbolicLink(atPath: link.path) == standalone.path)
    }

    @Test func failsWhenNoFolderIsUsable() throws {
        let outcome = CLIInstaller(folders: [root.appending(path: "missing")]).install(executable: try executable())
        guard case .failed = outcome else {
            Issue.record("expected a failure")
            return
        }
    }
}
