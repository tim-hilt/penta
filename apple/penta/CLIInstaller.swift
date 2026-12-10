import Foundation

/// Links the app's executable as `penta` into a folder on the user's `PATH`, so
/// the CLI mode (ADR-0043) runs from any terminal.
struct CLIInstaller {
    enum Outcome: Equatable {
        case linked(URL)
        /// Why nothing was linked, worded for the user.
        case failed(String)
    }

    /// Candidates in order of preference; the first one that exists is used.
    let folders: [URL]

    init(folders: [URL] = CLIInstaller.pathFolders) { self.folders = folders }

    /// Folders usually on `PATH`. The sandbox hides the real home from `NSHomeDirectory()`, so ask the user database.
    static var pathFolders: [URL] {
        let home = getpwuid(getuid()).map { URL(filePath: String(cString: $0.pointee.pw_dir)) }
        return (home.map { [$0.appending(path: ".local/bin"), $0.appending(path: "bin")] } ?? [])
            + [URL(filePath: "/opt/homebrew/bin"), URL(filePath: "/usr/local/bin")]
    }

    func install(executable: URL) -> Outcome {
        let files = FileManager.default
        var failure = "No folder for the link exists. Create ~/.local/bin and try again."
        for folder in folders where files.fileExists(atPath: folder.path) {
            let link = folder.appending(path: "penta")
            do {
                // Replace our own earlier link; never a real file.
                if (try? files.destinationOfSymbolicLink(atPath: link.path)) != nil {
                    try files.removeItem(at: link)
                } else if files.fileExists(atPath: link.path) {
                    failure = "\(link.path) exists and is not a link; remove it first."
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
