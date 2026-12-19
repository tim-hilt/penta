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
    @State private var drawings = DrawingsModel.forLaunch()
    @State private var tasks = TasksModel.forLaunch()
    @State private var notes = NotesModel.forLaunch()
    @State private var bookmarks = BookmarksModel.forLaunch()
    @State private var themes = ThemeStore.forLaunch()

    var body: some Scene {
        // One window for now: a second would let the same Drawing be open twice, and the two autosaves
        // would overwrite each other's changes. iOS and iPadOS get one window as the app does not
        // declare multiple scenes.
        #if os(macOS)
            Window(Text(verbatim: "Penta"), id: "main") {
                AppWindow().firstLaunchWindowSize().environment(cloud)
                    .environment(readerSettings).environment(library).environment(drawings).environment(tasks)
                    .environment(notes)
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
                AppWindow().environment(cloud).environment(readerSettings)
                    .environment(library).environment(drawings).environment(tasks).environment(notes).environment(
                        bookmarks
                    )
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

/// A Window's `ContentView`, with the Window's own state made once, over the shared models, when it first
/// shows. Not in the scene's content, which SwiftUI runs again whenever a model read there changes:
/// each run would make (and drop) a whole new state.
private struct AppWindow: View {
    @Environment(TasksModel.self) private var tasks
    @Environment(NotesModel.self) private var notes
    @Environment(BookmarksModel.self) private var bookmarks
    @Environment(LibraryModel.self) private var library
    @Environment(DrawingsModel.self) private var drawings
    @State private var made = Made()

    /// Keeps the `ContentView` first made; not observed, so keeping it redraws nothing.
    @MainActor private final class Made {
        private var view: ContentView?

        func view(_ make: () -> ContentView) -> ContentView {
            if let view { return view }
            let made = make()
            view = made
            return made
        }
    }

    var body: some View {
        made.view {
            ContentView(
                tasksWindow: .forLaunch(over: tasks), notesWindow: .forLaunch(over: notes),
                bookmarksWindow: .forLaunch(over: bookmarks), libraryWindow: .forLaunch(over: library),
                drawingsWindow: .forLaunch(over: drawings), navigation: .forLaunch())
        }
    }
}
