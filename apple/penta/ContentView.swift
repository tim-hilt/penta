import SwiftUI

/// A Window: the five Contexts as tabs (a tab bar on an iPhone, a sidebar on an iPad),
/// or in a Mac's sidebar, whose Tasks section lists the Filters; each with its own stack of
/// pushed screens; while a Drawing or a Book is open, that alone (over the tabs, which a Gallery
/// Swipe shows: `ItemCover`). On
/// iPhone and iPad Settings is a sheet over the tabs.
struct ContentView: View {
    /// What this Window shows of Drawings, over the shared model.
    @State private var drawingsWindow: DrawingsWindow
    #if os(iOS)
        @State private var addButtons = AddButtons()
        @State private var gallerySwipe = GallerySwipe()
    #endif
    @State private var navigation: AppNavigation
    /// What this Window shows of Tasks, over the shared model.
    @State private var tasksWindow: TasksWindow
    /// What this Window shows of Notes, over the shared model.
    @State private var notesWindow: NotesWindow
    /// What this Window shows of Bookmarks, over the shared model.
    @State private var bookmarksWindow: BookmarksWindow
    /// What this Window shows of Books, over the shared model.
    @State private var libraryWindow: LibraryWindow
    @Environment(LibraryModel.self) private var library
    @Environment(DrawingsModel.self) private var drawings
    @Environment(CloudBackingModel.self) private var cloud
    @Environment(TasksModel.self) private var tasks
    @Environment(NotesModel.self) private var notes
    @Environment(ThemeStore.self) private var themes
    @Environment(ReaderSettings.self) private var readerSettings
    @Environment(BookmarksModel.self) private var bookmarks
    @Environment(\.horizontalSizeClass) private var sizeClass
    @Environment(\.scenePhase) private var scenePhase
    @Environment(\.palette) private var palette
    @Environment(\.appearsActive) private var appearsActive
    @Environment(\.colorScheme) private var colorScheme
    #if os(macOS)
        @Environment(\.openSettings) private var openSettings
    #endif

    init(
        tasksWindow: TasksWindow, notesWindow: NotesWindow, bookmarksWindow: BookmarksWindow,
        libraryWindow: LibraryWindow, drawingsWindow: DrawingsWindow, navigation: AppNavigation
    ) {
        _tasksWindow = State(initialValue: tasksWindow)
        _notesWindow = State(initialValue: notesWindow)
        _bookmarksWindow = State(initialValue: bookmarksWindow)
        _libraryWindow = State(initialValue: libraryWindow)
        _drawingsWindow = State(initialValue: drawingsWindow)
        _navigation = State(initialValue: navigation)
    }

    var body: some View {
        Group {
            #if os(macOS)
                if isShowingItem { openItem(goToGallery: closeItem) } else { split }
            #else
                ItemCover(swipe: gallerySwipe, isOpen: isShowingItem, close: closeItem) {
                    tabs
                } item: {
                    openItem(goToGallery: $0)
                }
            #endif
        }
        // A Task sheet shows the menu itself, over it.
        .commandMenuLayer(isCovered: navigation.selected == .tasks && tasksWindow.isShowingSheet)
        .opensWebLinks()
        #if os(iOS)
            .sheet(isPresented: Bindable(navigation).isShowingSettings) { SettingsView().themed() }
        #endif
        .onOpenURL {
            // The Share extension opens the app with `penta://share` (on a Mac, the app may be in front already).
            if $0 == AppLinks.share { return exchangeWithShareExtension() }
            links.follow($0, cloudFolder: cloud.drawingsFolder)
        }
        .task { attachCloudBacking() }
        .task { await tasks.followChangesFromOutside() }
        // A tapped Due notification opens its Task's sheet.
        .onChange(of: tasks.notifier?.tappedTask, initial: true) {
            guard let id = tasks.notifier?.tappedTask, let link = URL(string: "penta://tasks/\(id)") else { return }
            links.follow(link)
            tasks.notifier?.handledTap()
        }
        // A new Window opens on the Context of the one in front.
        .onChange(of: appearsActive, initial: true) { if appearsActive { navigation.rememberSelected() } }
        .onChange(of: isShowingItem, initial: true) { navigation.isItemOpen = isShowingItem }
        .onChange(of: openedItem?.id) {
            if let item = openedItem { RecentItems().record(item.context, id: item.id) }
        }
        .onChange(of: cloud.progress, initial: true) { drawings.syncProgress = cloud.progress }
        .onChange(of: cloud.status, initial: true) { drawings.syncStatus = cloud.status }
        .onChange(of: scenePhase, initial: true) { exchangeWithShareExtension() }
        // A Filter on dates shows other Tasks once the day, or the zone, has changed.
        .onReceive(NotificationCenter.default.publisher(for: .NSCalendarDayChanged)) { _ in tasks.syncDidChange() }
        .onReceive(NotificationCenter.default.publisher(for: NSNotification.Name.NSSystemTimeZoneDidChange)) { _ in
            tasks.syncDidChange()
        }
        .onReceive(NotificationCenter.default.publisher(for: .NSSystemClockDidChange)) { _ in tasks.syncDidChange() }
        .onChange(of: scenePhase) {
            cloud.appBecame(inFront: scenePhase == .active)
            if scenePhase == .background { tasks.commit() }
        }
        .task {
            guard AppNavigation.opensSettingsAtLaunch else { return }
            #if os(iOS)
                // Not set in `forLaunch`: a sheet that is presented from the first frame is dropped.
                navigation.isShowingSettings = true
            #else
                openSettings()
            #endif
        }
        #if os(macOS)
            .navigationTitle(title)
            // A Mac app quits without going to the background first.
            .onReceive(NotificationCenter.default.publisher(for: NSApplication.willTerminateNotification)) { _ in
                tasks.commit()
            }
        #endif
        // Outermost, so that the whole Window's tree reads it from the environment.
        .environment(navigation).environment(tasksWindow).environment(notesWindow).environment(bookmarksWindow)
        .environment(libraryWindow).environment(drawingsWindow)
        .focusedSceneValue(\.navigation, navigation).focusedSceneValue(\.tasksWindow, tasksWindow)
    }
}

extension ContentView {
    private var isShowingItem: Bool { drawingsWindow.open != nil || libraryWindow.open != nil }

    /// The Mac Window's title: the open Item's, else the Context's.
    private var title: String {
        drawingsWindow.open?.name ?? libraryWindow.open?.title ?? String(localized: navigation.selected.title)
    }

    private var links: AppLinks {
        AppLinks(
            navigation: navigation, drawings: drawingsWindow, books: libraryWindow, tasks: tasksWindow,
            notes: notesWindow,
            bookmarks: bookmarksWindow)
    }

    /// Takes in what the Share extension Saved or handed over and opens it: a Bookmark, or a Book once
    /// the Gallery has Imported it. Tells the extension what is Saved.
    private func exchangeWithShareExtension() {
        if let arrived = bookmarks.exchangeWithShareExtension(tags: tasks.allTags.map(\.name)) { links.show(arrived) }
        if library.takeSharedBooks() { links.follow(URL(string: "penta://\(AppContext.books.rawValue)")!) }
    }

    /// The open Drawing or Book, which `goToGallery` leaves.
    @ViewBuilder private func openItem(goToGallery: @escaping () -> Void) -> some View {
        if let drawing = drawingsWindow.open {
            DrawingView(
                drawing: drawing, export: DrawingCopy(name: drawing.name, window: drawingsWindow),
                onBack: goToGallery
            )
            // A fresh view per Drawing: its geometry is requested once.
            .id(drawing.name)
        } else if let book = libraryWindow.open {
            // A new Reader per Book, so that nothing of the previous one carries over.
            OpenBookView(book: book, onGoToGallery: goToGallery).id(book.id)
        }
    }

    /// Closes the open Drawing or Book at once.
    private func closeItem() {
        if drawingsWindow.open != nil { drawingsWindow.close() } else { libraryWindow.closeBook() }
    }

    /// The Item shown in front, whichever Context and however it was opened, if any; what the
    /// Command Menu lists as recent.
    private var openedItem: (context: AppContext, id: String)? {
        if let name = drawingsWindow.open?.name, let id = drawings.drawings.first(where: { $0.name == name })?.itemID {
            return (.drawings, id)
        }
        if let id = libraryWindow.open?.id { return (.books, id) }
        return switch navigation.selected {
        case .tasks: tasksWindow.editing.last.map { (.tasks, $0) }
        case .notes: notesWindow.openID.map { (.notes, $0) }
        case .bookmarks: (bookmarksWindow.openID ?? bookmarksWindow.detailsID).map { (.bookmarks, $0) }
        default: nil
        }
    }

    /// The shown Context, Filters list or Filter, as the sidebar's selection.
    private var destination: Binding<TabDestination> {
        let isStacked = sizeClass == .compact
        return Binding(
            get: { TabDestination(selected: navigation.selected, list: tasksWindow.list, isStacked: isStacked) },
            set: { $0.select(in: navigation, tasks: tasksWindow) })
    }

    #if os(macOS)
        /// The Contexts sidebar, as in Mail, beside what it selects.
        private var split: some View {
            NavigationSplitView {
                ContextsSidebar(selection: destination)
            } detail: {
                detail(of: destination.wrappedValue)
            }
            .filterRequests()
            .contextTrackpadSwipe(navigation: navigation, tasks: tasksWindow)
        }

        /// The stack of the sidebar's selection. Nothing is pushed on the Filters list: the sidebar always
        /// leads back to it, and opening a Filter there selects that Filter's row.
        @ViewBuilder private func detail(of destination: TabDestination) -> some View {
            switch destination {
            case .filters:
                NavigationStack(path: Binding(get: { [] }, set: { $0.last.map { tasksWindow.list = .filter($0) } })) {
                    ContextFirstScreen(context: .tasks)
                }
            case .filter(let id):
                NavigationStack { FilterView(id: id) }.id(id)
            case .context(let context):
                ContextRoot(context: context).id(context)
            }
        }
    #else
        /// Tasks' first screen, the Filters list, with the Filter shown pushed on it.
        private var tasksStack: some View {
            ContextRoot(context: .tasks)
        }

        @ViewBuilder private var tabs: some View {
            if UIDevice.current.userInterfaceIdiom == .phone { phoneTabs } else { adaptiveTabs }
        }

        /// An iPhone's tabs, in the app's own tab bar controller: what the `TabView` gets from SwiftUI's
        /// environment, its hosting controllers get here.
        private var phoneTabs: some View {
            ContextTabs(
                navigation: navigation, addButtons: addButtons, gallerySwipe: gallerySwipe,
                makeRoot: { context in
                    AnyView(
                        ContextRoot(context: context)
                            .environment(navigation).environment(library).environment(cloud).environment(tasks)
                            .environment(notes).environment(bookmarks).environment(themes)
                            .environment(tasksWindow).environment(notesWindow).environment(bookmarksWindow)
                            .environment(libraryWindow).environment(drawings).environment(drawingsWindow)
                            .environment(readerSettings).environment(addButtons)
                            .environment(\.palette, palette)
                            .addButtonPlacement(from: addButtons))
                }
            )
            .ignoresSafeArea()
            .filterRequests()
        }

        /// The tabs of an iPad: a tab bar or a sidebar.
        private var adaptiveTabs: some View {
            let isStacked = sizeClass == .compact
            let selection = destination
            return TabView(selection: selection) {
                // Tasks: one tab in the tab bar, a section of the Filters list and its Filters in the sidebar.
                Tab(value: TabDestination.context(.tasks)) {
                    tasksStack
                } label: {
                    tabLabel(.tasks)
                }
                .defaultVisibility(.hidden, for: .sidebar)
                // Not in a stack: the tab bar of a phone would show them (`defaultVisibility` doesn't hide them there).
                // Each shows the one Tasks stack, so that a folded sidebar (only the Tasks tab) leaves a Filter
                // its way back to the Filters list; only the selected one, as they share its path.
                if !isStacked {
                    TabSection {
                        Tab(value: TabDestination.filters) {
                            if selection.wrappedValue == .filters { tasksStack }
                        } label: {
                            Label("Filter List", systemImage: "list.bullet")
                        }
                        .badge(tasks.filters.count)
                        .defaultVisibility(.hidden, for: .tabBar)
                        // Not nested in a "Filters" section: the tab bar of a folded sidebar would show that.
                        ForEach(tasks.filters) { filter in
                            Tab(
                                filter.title, systemImage: "line.3.horizontal.decrease",
                                value: TabDestination.filter(filter.id)
                            ) {
                                if selection.wrappedValue == .filter(filter.id) { tasksStack }
                            }
                            // Nothing at 0.
                            .badge(Int(filter.matches))
                            .contextMenu { FilterMenu(filter: filter) }
                            .defaultVisibility(.hidden, for: .tabBar)
                        }
                    } header: {
                        AppContext.tasks.label
                    }
                    .sectionActions {
                        Button("New Filter", systemImage: "plus", action: tasksWindow.newFilter)
                            .accessibilityIdentifier("add-filter-sidebar")
                    }
                }
                ForEach(AppContext.allCases.filter { $0 != .tasks }) { context in
                    Tab(value: TabDestination.context(context)) {
                        ContextRoot(context: context)
                    } label: {
                        tabLabel(context)
                    }
                }
            }
            .defaultAdaptableTabBarPlacement(.sidebar)
            .tabViewStyle(.sidebarAdaptable)
            .tabViewSidebarHeader { CommandMenuField() }
            .filterRequests()
            .tabBarMinimizeBehavior(.onScrollDown)
            .addButtonAccessory(addButtons)
            // Nor their keyboard shortcuts under an open Drawing or Book.
            .disabled(isShowingItem)
        }

        /// The Context's tab label; unselected under a Theme, its symbol in the Theme's text colour.
        private func tabLabel(_ context: AppContext) -> some View {
            let isSelected = navigation.selected == context
            let style = UITraitCollection(userInterfaceStyle: colorScheme == .dark ? .dark : .light)
            return context.label(
                color: palette.isThemed && !isSelected ? palette.textColors.text.resolvedColor(with: style) : nil)
        }
    #endif

    /// Lets Cloud Backing Sync the Drawings, and the Drawings tell it
    /// of changes. Not for the temporary stores of UI tests and screenshots.
    private func attachCloudBacking() {
        guard let stateDirectory = drawings.syncStateDirectory else { return }
        drawings.onLocalChange = { [cloud] in cloud.drawingsChanged() }
        cloud.startSyncing(root: .documentsDirectory, stateDirectory: stateDirectory) {
            [drawings, library, bookmarks, tasks, notes, themes] context, names in
            switch context {
            case .drawings: drawings.syncDidChange(names)
            case .books: library.syncDidChange()
            case .bookmarks: bookmarks.syncDidChange()
            case .tasks: tasks.syncDidChange()
            case .notes: notes.syncDidChange()
            case .themes: themes.reload()
            }
        }
    }
}

extension AppNavigation {
    /// `-UITestingOpenSettings` (used by `make screenshot SCREEN=settings`)
    /// shows Settings (the sheet) over an empty temporary Gallery.
    static var opensSettingsAtLaunch: Bool {
        ProcessInfo.processInfo.arguments.contains("-UITestingOpenSettings")
    }

    /// The navigation for this launch. The `-UITesting…` launch arguments
    /// (temporary stores, `make screenshot`) start on Drawings (Books for
    /// `-UITestingOpenBooks` and `-UITestingOpenReader`, Tasks for `-UITestingOpenTasks`
    /// and `-UITestingOpenTaskSheet`, Notes for `-UITestingOpenNotes` and `-UITestingOpenNote`, Bookmarks for `-UITestingOpenBookmarks`,
    /// `-UITestingOpenArticle` and `-UITestingOpenBookmarkDetails`) and leave the Device's last AppContext alone.
    @MainActor
    static func forLaunch() -> AppNavigation {
        guard ProcessInfo.processInfo.arguments.contains(where: { $0.hasPrefix("-UITesting") }) else {
            return AppNavigation()
        }
        let navigation = AppNavigation(remembering: nil)
        let arguments = ProcessInfo.processInfo.arguments
        navigation.isShowingCommandMenu = arguments.contains("-UITestingOpenCommandMenu")
        if opensSettingsAtLaunch || arguments.contains("-UITestingOpenSampleDrawing") {
            navigation.selected = .drawings
        } else if arguments.contains("-UITestingOpenTasks") || arguments.contains("-UITestingOpenTaskSheet") {
            navigation.selected = .tasks
        } else if arguments.contains("-UITestingOpenNotes") || arguments.contains("-UITestingOpenNote") {
            navigation.selected = .notes
        } else if [
            "-UITestingOpenBookmarks", "-UITestingOpenArticle", "-UITestingOpenBookmarkDetails",
            "-UITestingFindInArticle",
        ].contains(where: arguments.contains) {
            navigation.selected = .bookmarks
        } else if arguments.contains("-UITestingOpenBooks") || arguments.contains("-UITestingOpenReader") {
            navigation.selected = .books
        }
        return navigation
    }
}
