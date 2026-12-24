import SwiftUI

/// The entry point: the CLI (ADR-0043) before any SwiftUI starts, the app otherwise.
@main
enum Launcher {
    static func main() {
        #if os(macOS)
            if CLIMode.isCLI(CommandLine.arguments) { exit(CLIMode.run(CommandLine.arguments)) }
        #endif
        TestLaunch.removeLeftovers()
        PentaApp.main()
    }
}

struct PentaApp: App {
    #if os(macOS)
        init() { MainWindowFrame.prepare() }  // before the window saves its frame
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
    @State private var appearancePreview = AppearancePreview()
    /// Which Window has which Item open, for all Windows.
    @State private var openItems = OpenItems()

    var body: some Scene {
        // Each Window is a complete app over the shared models. Mac: a window group (File → New Window, ⌘N),
        // not restored, so a relaunch opens one Window; the app stays running when the last one closes.
        // iPad: the Info.plist declares multiple scenes. iPhone has one.
        #if os(macOS)
            WindowGroup("Penta", id: "main") {
                AppWindow().firstLaunchWindowSize().environment(\.openItems, openItems).environment(cloud)
                    .environment(readerSettings).environment(library).environment(drawings).environment(tasks)
                    .environment(notes)
                    .environment(bookmarks).appliesAppearance().appliesAccentColor().environment(appearancePreview)
            }
            .restorationBehavior(.disabled)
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
                    .environment(notes).environment(bookmarks).appliesAccentColor()
            }
        #else
            WindowGroup {
                AppWindow().environment(\.openItems, openItems).environment(cloud).environment(readerSettings)
                    .environment(library).environment(drawings).environment(tasks).environment(notes).environment(
                        bookmarks
                    )
                    .appliesAppearance().appliesAccentColor().environment(appearancePreview)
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
