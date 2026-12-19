import Foundation
import Testing

@testable import penta

@MainActor @Suite struct CommandRunnerTests {
    /// A window's models over temporary stores, where a download fails (a Bookmark is Saved with its
    /// Address only), and the Settings Commands counted.
    @MainActor private struct Window {
        let links: AppLinks
        let runner: CommandRunner
        let settingsOpened: Box
        /// Where the kept Theme and Appearance go.
        let settings = UserDefaults(suiteName: UUID().uuidString)!

        final class Box { var count = 0 }

        init() throws {
            let root = FileManager.default.temporaryDirectory
                .appending(path: "CommandRunnerTests-\(UUID().uuidString)", directoryHint: .isDirectory)
            let drawings = root.appending(path: "Drawings", directoryHint: .isDirectory)
            try FileManager.default.createDirectory(at: drawings, withIntermediateDirectories: true)
            let drawingsWindow = DrawingsWindow(
                over: DrawingsModel(store: DrawingStore(directory: drawings, cacheDirectory: root.appending(path: "C")))
            )
            let library = LibraryModel(
                core: try Library.open(root: root.appending(path: "Books").path),
                coversFolder: root.appending(path: "Covers"),
                defaults: UserDefaults(suiteName: root.lastPathComponent)!)
            let tasks = TasksModel(store: try TaskStore.withFilters(root: root.appending(path: "Tasks").path))
            let window = TasksWindow(over: tasks)
            window.list = .filter(tasks.filters[0].id)
            let bookmarks = BookmarksWindow(
                over: BookmarksModel(
                    store: try BookmarkStore.open(root: root.appending(path: "Bookmarks").path),
                    download: { _ in throw URLError(.notConnectedToInternet) }))
            let notes = NotesModel(store: try NoteStore.open(root: root.appending(path: "Notes").path))
            links = AppLinks(
                navigation: AppNavigation(remembering: nil), drawings: drawingsWindow,
                books: LibraryWindow(over: library),
                tasks: window,
                notes: NotesWindow(over: notes), bookmarks: bookmarks)
            let box = Box()
            settingsOpened = box
            runner = CommandRunner(links: links, settings: settings, openSettings: { box.count += 1 })
        }

        func typed(_ text: String) -> TaskQuickAdd {
            let field = TaskQuickAdd()
            field.replace(start: 0, end: UInt32(text.utf16.count), with: text)
            return field
        }
    }

    @Test func newTaskAddsTheTypedTextWithItsPriorityAndTagsWithoutSwitchingContext() throws {
        let window = try Window()
        window.links.navigation.selected = .notes

        window.runner.run(.newTask(title: "Buy milk"), field: window.typed("Buy milk p1 @home"))

        let task = try #require(window.links.tasks.tasks.first)
        #expect((task.title, task.priority, task.tags.map(\.name)) == ("Buy milk", 1, ["home"]))
        #expect(window.links.navigation.selected == .notes)
        #expect(window.links.navigation.confirmation != nil)
    }

    @Test func aFilterCommandShowsTheFilterInTasks() throws {
        let window = try Window()
        window.links.navigation.selected = .notes
        let id = try #require(window.links.tasks.model.filters.last).id

        window.runner.run(.filter(id: id), field: window.typed(""))

        #expect(window.links.navigation.selected == .tasks)
        #expect(window.links.tasks.list == .filter(id))
    }

    @Test func aThemeOrAppearanceCommandKeepsItForTheDevice() throws {
        let window = try Window()

        window.runner.run(.theme(id: "sky"), field: window.typed(""))
        window.runner.run(.appearance(appearance: .dark), field: window.typed(""))

        #expect(window.settings.string(forKey: Theme.key) == "sky")
        #expect(Appearance.stored(in: window.settings) == .dark)
    }

    @Test func addingATaskNeedsATitle() throws {
        let window = try Window()
        window.runner.addTask(from: window.typed("p1 @home"))
        #expect(window.links.tasks.tasks.isEmpty)
        #expect(window.links.navigation.confirmation == nil)
    }

    @Test func newTaskWithAnEmptyFieldOpensTheSheetInTasks() throws {
        let window = try Window()
        window.links.navigation.selected = .notes

        window.runner.run(.newTask(title: ""), field: window.typed(""))

        #expect(window.links.navigation.selected == .tasks)
        #expect(window.links.tasks.isAddingTask)
        #expect(window.links.tasks.tasks.isEmpty)
    }

    @Test func newNoteOpensANoteTitledFromTheText() throws {
        let window = try Window()
        window.runner.run(.newNote(title: "Plans"), field: window.typed("Plans"))

        #expect(window.links.navigation.selected == .notes)
        let id = try #require(window.links.notes.openID)
        #expect(window.links.notes.model.note(id: id)?.title == "Plans")
    }

    @Test func newDrawingOpensADrawingNamedFromTheTextOrByDate() throws {
        let window = try Window()
        window.runner.run(.newDrawing(name: "Floor plan"), field: window.typed("Floor plan"))
        #expect(window.links.navigation.selected == .drawings)
        #expect(window.links.drawings.open?.name == "Floor plan")

        window.links.drawings.close()
        window.runner.run(.newDrawing(name: ""), field: window.typed(""))
        #expect(window.links.drawings.open?.name.hasPrefix("Untitled") == true)
    }

    @Test func importBookShowsTheGalleryAndTheFilePicker() throws {
        let window = try Window()
        window.runner.run(.importBook, field: window.typed(""))
        #expect(window.links.navigation.selected == .books)
        #expect(window.links.books.isChoosingFiles)
    }

    @Test func openAndImportShowTheGalleryAndTheirFilePicker() throws {
        let window = try Window()
        window.links.navigation.selected = .tasks

        window.runner.run(.openFile, field: window.typed(""))
        #expect(window.links.navigation.selected == .drawings)
        #expect(window.links.drawings.picking == .open)

        window.runner.run(.importFile, field: window.typed(""))
        #expect(window.links.drawings.picking == .importCopy)
    }

    @Test func saveAsAndSaveACopyAskForTheOpenDrawingsFilePickerAndNothingWithoutOne() throws {
        let window = try Window()
        window.runner.run(.saveAs, field: window.typed(""))
        window.runner.run(.saveACopy, field: window.typed(""))
        #expect(window.links.drawings.picking == nil)

        window.runner.run(.newDrawing(name: "Plan"), field: window.typed(""))
        window.runner.run(.saveAs, field: window.typed(""))
        #expect(window.links.drawings.picking == .saveAs)
        window.runner.run(.saveACopy, field: window.typed(""))
        #expect(window.links.drawings.picking == .saveACopy)
    }

    @Test func goToSwitchesContextAndSettingsOpensSettings() throws {
        let window = try Window()
        window.runner.run(.goTo(context: .bookmarks), field: window.typed(""))
        #expect(window.links.navigation.selected == .bookmarks)

        window.runner.run(.settings, field: window.typed(""))
        #expect(window.settingsOpened.count == 1)
    }

    @Test func saveBookmarkSavesTheAddressAndOpensOneSavedAlready() async throws {
        let window = try Window()
        await window.runner.saveBookmark("https://penta.app/x")
        let saved = try #require(window.links.bookmarks.model.bookmarks.first)
        #expect(saved.address == "https://penta.app/x")
        #expect(window.links.navigation.selected == .tasks, "Saving leaves the Context alone")
        #expect(window.links.navigation.confirmation != nil)

        await window.runner.saveBookmark("https://penta.app/x")
        #expect(window.links.bookmarks.model.bookmarks.count == 1)
        #expect(window.links.navigation.selected == .bookmarks)
        #expect(window.links.bookmarks.detailsID == saved.id)
    }

    private func item(
        _ context: CommandContext, id: String, snippet: String = "", matched: Range<UInt32> = 0..<0
    ) -> CommandItem {
        CommandItem(
            context: context, id: id, title: "", snippet: snippet, matchedStart: matched.lowerBound,
            matchedEnd: matched.upperBound, priority: 0, tags: [])
    }

    @Test func openingANoteFoundByItsBodyHasItScrollToTheMatchAsWritten() throws {
        let window = try Window()
        let notes = window.links.notes
        notes.add()
        let id = try #require(notes.openID)
        notes.model.save(id: id, title: "Plan", body: "Visit the Café\n")
        notes.openID = nil

        window.runner.open(item(.notes, id: id, snippet: "Visit the Café", matched: 10..<14))

        #expect(notes.openID == id)
        #expect(notes.takeRevealing(in: "other") == nil, "only for the Note found")
        #expect(notes.takeRevealing(in: id) == "Café")
        #expect(notes.takeRevealing(in: id) == nil, "asked for once")
    }

    @Test func aNoteFoundByItsTitleOrAnotherItemOpensWithoutScrolling() throws {
        let window = try Window()
        let notes = window.links.notes
        notes.add()
        let id = try #require(notes.openID)
        notes.model.save(id: id, title: "Plan", body: "Visit the Café\n")
        notes.openID = nil

        window.runner.open(item(.notes, id: id, snippet: "Visit the Café"))
        #expect(notes.openID == id)
        #expect(notes.revealing == nil)

        window.runner.open(item(.bookmarks, id: "x", snippet: "Visit the Café", matched: 10..<14))
        #expect(notes.revealing == nil)
    }
}
