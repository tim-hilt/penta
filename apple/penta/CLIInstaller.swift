import Foundation

/// Links the app's executable as `penta` into a folder on the user's `PATH`, so
/// the CLI mode (ADR-0043) runs from any terminal.
struct CLIInstaller {
    enum Outcome: Equatable {
        case linked(URL)
        /// Why nothing was linked, worded for the user.
        case failed(String)
    }

    /// Candidates in order of preference: the link goes into the first that exists and takes it.
    let folders: [URL]

    init(folders: [URL] = CLIInstaller.pathFolders) { self.folders = folders }

    /// Folders usually on `PATH`. The sandbox hides the real home from `NSHomeDirectory()`, so ask the user database.
    static var pathFolders: [URL] {
        let home = getpwuid(getuid()).map { URL(filePath: String(cString: $0.pointee.pw_dir)) }
        return (home.map { [$0.appending(path: ".local/bin"), $0.appending(path: "bin")] } ?? [])
            + [URL(filePath: "/opt/homebrew/bin"), URL(filePath: "/usr/local/bin")]
    }

    /// Links `executable` as `penta` into the first of `folders` that takes it. Replaces an earlier
    /// link to an app's executable of that name (the app may have moved since), never a file or a
    /// link to another program.
    func install(executable: URL) -> Outcome {
        let files = FileManager.default
        var failure = "No folder for the link exists. Create ~/.local/bin and try again."
        for folder in folders where files.fileExists(atPath: folder.path) {
            let link = folder.appending(path: "penta")
            let target = try? files.destinationOfSymbolicLink(atPath: link.path)
            do {
                if target?.hasSuffix(".app/Contents/MacOS/\(executable.lastPathComponent)") == true {
                    try files.removeItem(at: link)
                } else if target != nil || files.fileExists(atPath: link.path) {
                    failure = "\(link.path) exists and is not this app's link; remove it first."
                    continue
                }
                try files.createSymbolicLink(at: link, withDestinationURL: executable)
                return .linked(link)
            } catch {
                failure = "Could not write to \(folder.path): \(error.localizedDescription)"
            }
        }
        return .failed(failure)
    }
}
