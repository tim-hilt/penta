import Foundation

extension NotesModel {
    /// The Notes folder in the app's Documents, which Files and Finder show.
    static let documentsFolder = URL.documentsDirectory.appending(path: "Notes", directoryHint: .isDirectory)

    /// The Notes for this launch: the Notes folder. For UI tests and screenshots (`-UITesting…`) it
    /// is empty and temporary, with sample Notes when launched with `-UITestingOpenNotes`
    /// or `-UITestingOpenNote`. `-UITestingManyNotes` adds older
    /// ones, enough for the list to scroll.
    @MainActor
    static func forLaunch() -> NotesModel {
        let arguments = ProcessInfo.processInfo.arguments
        guard arguments.contains(where: { $0.hasPrefix("-UITesting") }) else {
            return NotesModel(store: openOrTemporary(documentsFolder))
        }
        let folder = temporaryFolder()
        let store = openOrTemporary(folder)
        if arguments.contains("-UITestingOpenNote") || arguments.contains("-UITestingOpenNotes") {
            addSamples(to: store, in: folder, many: arguments.contains("-UITestingManyNotes"))
        }
        return NotesModel(store: store)
    }

    /// The sample Notes, newest first and one second apart, so that the list is in the same order at every
    /// launch: Notes made together tie on their time and would be ordered by their random Item ID. With
    /// `many`, enough older ones for the list to scroll. `folder` is where `store` keeps its Notes.
    static func addSamples(to store: NoteStore, in folder: URL, many: Bool) {
        var samples = [
            ("Reply to Anna", "About the trip: *train* or **plane**?\n", ["personal"]),
            (
                "Reading list",
                """
                ## Next up
                - `Rust` in **Action**
                - A [book](https://example.com) on *design*
                1. First
                1. Second
                > Read a little every day
                """,
                ["books", "personal"]
            ),
            ("", "Buy oat milk\nand bread", []),
            ("Read the [docs](https://example.com) first", "", []),
        ]
        if many { samples += (1...30).map { ("Note \($0)", "", []) } }
        let newest = Date.now
        for (age, (title, body, tags)) in samples.enumerated() {
            guard let note = try? store.create(tags: tags),
                (try? store.edit(id: note.id, title: title, body: body)) != nil
            else { continue }
            // The store has no way to set `updated`, so the sample rewrites it in the Note's file.
            let file = folder.appending(path: "\(note.id).md")
            guard let text = try? String(contentsOf: file, encoding: .utf8) else { continue }
            let updated = newest.addingTimeInterval(-Double(age)).formatted(.iso8601)
            let stamped = text.split(separator: "\n", omittingEmptySubsequences: false)
                .map { $0.hasPrefix("updated: ") ? "updated: \(updated)" : String($0) }.joined(separator: "\n")
            try? stamped.write(to: file, atomically: true, encoding: .utf8)
        }
    }

    private static func temporaryFolder() -> URL {
        FileManager.default.temporaryDirectory.appending(
            path: "pentaUITests-\(UUID().uuidString)/Notes", directoryHint: .isDirectory)
    }

    /// The store in `folder`, created if needed. Where that fails, a temporary one: the app still
    /// runs, its Notes just don't stay.
    private static func openOrTemporary(_ folder: URL) -> NoteStore {
        (try? NoteStore.open(root: folder.path)) ?? (try! NoteStore.open(root: temporaryFolder().path))
    }
}
