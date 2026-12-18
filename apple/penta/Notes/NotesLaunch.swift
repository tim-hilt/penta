import Foundation

extension NotesModel {
    /// The Notes folder in the app's Documents, which Files and Finder show.
    static let documentsFolder = URL.documentsDirectory.appending(path: "Notes", directoryHint: .isDirectory)

    /// The Notes for this launch: the Notes folder. For UI tests and screenshots (`-UITesting…`) it
    /// is empty and temporary, with sample Notes when launched with `-UITestingOpenNotes`, and
    /// also the "Reading list" open with `-UITestingOpenNote`. `-UITestingManyNotes` adds older
    /// ones, enough for the list to scroll.
    @MainActor
    static func forLaunch() -> NotesModel {
        let arguments = ProcessInfo.processInfo.arguments
        guard arguments.contains(where: { $0.hasPrefix("-UITesting") }) else {
            return NotesModel(store: openOrTemporary(documentsFolder), defaults: .standard)
        }
        let store = openOrTemporary(temporaryFolder())
        let opensNote = arguments.contains("-UITestingOpenNote")
        if opensNote || arguments.contains("-UITestingOpenNotes") {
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
            if arguments.contains("-UITestingManyNotes") { samples += (1...30).map { ("Note \($0)", "", []) } }
            for (title, body, tags) in samples.reversed() {
                guard let note = try? store.create(tags: tags) else { continue }
                _ = try? store.edit(id: note.id, title: title, body: body)
            }
        }
        let model = NotesModel(store: store)
        if opensNote { model.openID = model.notes.first { $0.title == "Reading list" }?.id }
        return model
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
