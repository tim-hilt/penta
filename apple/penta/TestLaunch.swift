import Foundation

/// A launch by UI tests, screenshots or as the host of unit tests. All of them write temporary
/// Libraries and stores, which nothing else removes: each such launch starts by deleting them.
enum TestLaunch {
    static var isCurrent: Bool {
        ProcessInfo.processInfo.arguments.contains { $0.hasPrefix("-UITesting") }
            || ProcessInfo.processInfo.environment["XCTestConfigurationFilePath"] != nil
    }

    /// Call before the app makes its temporary folders.
    static func removeLeftovers() {
        guard isCurrent else { return }
        empty(.temporaryDirectory, inside: .homeDirectory)
    }

    /// Deletes what is in `folder`, but only if it lies inside `container`.
    static func empty(_ folder: URL, inside container: URL) {
        let files = FileManager.default
        guard folder.resolvingSymlinksInPath().path.hasPrefix(container.resolvingSymlinksInPath().path + "/"),
            let names = try? files.contentsOfDirectory(atPath: folder.path)
        else { return }
        for name in names { try? files.removeItem(at: folder.appending(path: name)) }
    }
}
