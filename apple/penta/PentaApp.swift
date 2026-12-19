import SwiftUI

/// The entry point: the CLI (ADR-0043) before any SwiftUI starts, the app otherwise.
@main
enum Launcher {
    static func main() {
        #if os(macOS)
            if CLIMode.isCLI(CommandLine.arguments) { exit(CLIMode.run(CommandLine.arguments)) }
        #endif
        PentaApp.main()
    }
}

struct PentaApp: App {
    #if os(macOS)
        init() { _ = MainWindowFrame.applies }  // before the window saves its frame
    #else
        /// UI tests (`-UITesting…`) run without UIKit animations: a row's context menu, with the row
        /// draggable, would never let the app idle, so each step on it waited 60 s.
        init() {
            if ProcessInfo.processInfo.arguments.contains(where: { $0.hasPrefix("-UITesting") }) {
                UIView.setAnimationsEnabled(false)
            }
        }
    #endif

    @State private var cloud = CloudBackingModel()
    @State private var readerSettings = ReaderSettings.forLaunch()
    @State private var library = LibraryModel.forLaunch()
    @State private var tasks = TasksModel.forLaunch()
    @State private var notes = NotesModel.forLaunch()
    @State private var bookmarks = BookmarksModel.forLaunch()
    @State private var themes = ThemeStore.forLaunch()

    var body: some Scene {
        // One window (spec: Gallery → Canvas → back). A second window would
        // have its own Gallery, so the same Drawing could be open twice and
        // the two autosaves would overwrite each other's changes. iOS and
        // iPadOS get one window as the app does not declare multiple scenes.
        #if os(macOS)
            Window(Text(verbatim: "Penta"), id: "main") {
                ContentView(
                    tasksWindow: .forLaunch(over: tasks), notesWindow: .forLaunch(over: notes),
                    bookmarksWindow: .forLaunch(over: bookmarks), libraryWindow: .forLaunch(over: library)
                ).firstLaunchWindowSize().environment(cloud)
                    .environment(readerSettings).environment(library).environment(tasks).environment(notes)
                    .environment(bookmarks).appliesAppearance().appliesTheme().environment(themes)
            }
            .commands {
                GoCommands()
                FilterCommands()
                ReaderCommands(settings: readerSettings)
                CanvasCommands()
                ImportCommands()
                DrawingFileCommands()
                AppearanceCommands()
                FormatCommands()
            }
            // ⌘, opens it.
            Settings {
                SettingsView().environment(cloud).environment(readerSettings).environment(library).environment(tasks)
                    .environment(notes).environment(bookmarks).appliesTheme().environment(themes)
            }
        #else
            WindowGroup {
                ContentView(
                    tasksWindow: .forLaunch(over: tasks), notesWindow: .forLaunch(over: notes),
                    bookmarksWindow: .forLaunch(over: bookmarks), libraryWindow: .forLaunch(over: library)
                ).environment(cloud).environment(readerSettings)
                    .environment(library).environment(tasks).environment(notes).environment(bookmarks)
                    .appliesAppearance().appliesTheme().environment(themes)
            }
            .commands {
                GoCommands()
                FilterCommands()
                CanvasCommands()
                FormatCommands()
            }
        #endif
    }
}
