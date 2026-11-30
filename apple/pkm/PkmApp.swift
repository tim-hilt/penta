import SwiftUI

@main
struct PkmApp: App {
    #if os(macOS)
        init() {
            Self.registerLaunchChoices()
            _ = MainWindowFrame.applies  // before the window saves its frame
        }
    #else
        /// UI tests (`-UITesting…`) run without UIKit animations: a row's context menu, with the row
        /// draggable, would never let the app idle, so each step on it waited 60 s.
        init() {
            Self.registerLaunchChoices()
            if ProcessInfo.processInfo.arguments.contains(where: { $0.hasPrefix("-UITesting") }) {
                UIView.setAnimationsEnabled(false)
            }
        }
    #endif

    /// `-UITestingTheme=<id>` and `-UITestingAppearance=<light|dark>` (used by `make screenshot`) make
    /// that the Theme and Appearance for this launch without storing them. Not as `-theme <id>`: on
    /// the Mac a value argument keeps the window from appearing.
    private static func registerLaunchChoices() {
        for (flag, key) in [("-UITestingTheme=", Theme.key), ("-UITestingAppearance=", Appearance.key)] {
            guard let argument = ProcessInfo.processInfo.arguments.first(where: { $0.hasPrefix(flag) }) else {
                continue
            }
            UserDefaults.standard.register(defaults: [key: String(argument.dropFirst(flag.count))])
        }
    }

    @State private var cloud = CloudBackingModel()
    @State private var navigation = AppNavigation.forLaunch()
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
            Window(Text(verbatim: "pkm"), id: "main") {
                ContentView().firstLaunchWindowSize().environment(cloud).environment(navigation)
                    .environment(readerSettings).environment(library).environment(tasks).environment(notes)
                    .environment(bookmarks).appliesAppearance().appliesTheme().environment(themes)
            }
            .commands {
                GoCommands(navigation: navigation)
                FilterCommands(navigation: navigation, tasks: tasks)
                ReaderCommands(settings: readerSettings)
                CanvasCommands()
                ImportCommands()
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
                ContentView().environment(cloud).environment(navigation).environment(readerSettings)
                    .environment(library).environment(tasks).environment(notes).environment(bookmarks)
                    .appliesAppearance().appliesTheme().environment(themes)
            }
            .commands {
                FilterCommands(navigation: navigation, tasks: tasks)
                CanvasCommands()
                FormatCommands()
            }
        #endif
    }
}
