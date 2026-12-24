import Foundation
import Testing

@testable import penta

@Suite struct TestLaunchTests {
    private let home = FileManager.default.temporaryDirectory.appending(path: "TestLaunchTests-\(UUID().uuidString)")

    /// A folder holding what an earlier run left.
    private func folder(in parent: URL) throws -> URL {
        let folder = parent.appending(path: "tmp", directoryHint: .isDirectory)
        try FileManager.default.createDirectory(
            at: folder.appending(path: "Left/Books"), withIntermediateDirectories: true)
        try Data("x".utf8).write(to: folder.appending(path: ".hidden"))
        return folder
    }

    @Test func emptiesTheTemporaryFolderInTheAppsContainer() throws {
        let folder = try folder(in: home)
        TestLaunch.empty(folder, inside: home)
        #expect(try FileManager.default.contentsOfDirectory(atPath: folder.path) == [])
    }

    /// Without the sandbox (`make record-references`) the temporary folder is shared with other programs.
    @Test func leavesAFolderOutsideTheContainer() throws {
        let folder = try folder(in: home.appending(path: "elsewhere"))
        TestLaunch.empty(folder, inside: home.appending(path: "container"))
        #expect(try FileManager.default.contentsOfDirectory(atPath: folder.path).count == 2)
    }
}
