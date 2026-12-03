import SwiftUI

/// The single window: the five Contexts as tabs (a tab bar on an iPhone, a sidebar on an iPad),
/// or in a Mac's sidebar, whose Tasks section lists the Filters; each with its own stack of
/// pushed screens; or, while a Drawing or a Book is open, that alone. On
/// iPhone and iPad Settings is a sheet over the tabs.
struct ContentView: View {
    @State private var gallery = Gallery.forLaunch()
    #if os(iOS)
        @State private var pager = ContextPager()
    #endif
    @Environment(AppNavigation.self) private var navigation
    @Environment(LibraryModel.self) private var library
    @Environment(CloudBackingModel.self) private var cloud
    @Environment(TasksModel.self) private var tasks
    @Environment(NotesModel.self) private var notes
    @Environment(ThemeStore.self) private var themes
    @Environment(BookmarksModel.self) private var bookmarks
    @Environment(\.horizontalSizeClass) private var sizeClass
    @Environment(\.scenePhase) private var scenePhase
    @Environment(\.palette) private var palette
    @Environment(\.colorScheme) private var colorScheme
    #if os(macOS)
        @Environment(\.openSettings) private var openSettings
    #endif

    var body: some View {
        Group {
            if let drawing = gallery.open {
                DrawingView(
                    drawing: drawing, export: ExportedDrawing(name: drawing.name, gallery: gallery),
                    onBack: gallery.close
                )
                // A fresh view per Drawing: its geometry is requested once.
                .id(drawing.name)
            } else if let book = library.open {
                // A new Reader per Book, so that nothing of the previous one carries over.
                OpenBookView(book: book, onGoToGallery: library.closeBook).id(book.id)
            } else {
                #if os(macOS)
                    split
                #else
                    tabs
                #endif
            }
        }
        // A Task sheet shows the menu itself, over it.
        .commandMenuLayer(isCovered: navigation.selected == .tasks && tasks.isShowingSheet)
        .environment(gallery)
        #if os(iOS)
            .sheet(isPresented: Bindable(navigation).isShowingSettings) { SettingsView().themed() }
        #endif
        .onOpenURL {
            AppLinks(
                navigation: navigation, gallery: gallery, library: library, tasks: tasks, notes: notes,
                bookmarks: bookmarks
            ).follow($0)
        }
        .task { attachCloudBacking() }
        .onChange(of: gallery.open != nil || library.open != nil, initial: true) {
            navigation.isItemOpen = gallery.open != nil || library.open != nil
        }
        .onChange(of: openedItem?.id) {
            if let item = openedItem { RecentItems().record(item.context, id: item.id) }
        }
        .onChange(of: cloud.progress, initial: true) { gallery.syncProgress = cloud.progress }
        .onChange(of: cloud.status, initial: true) { gallery.syncStatus = cloud.status }
        // Takes in what the Share extension Saved, and tells it what is Saved.
        .onChange(of: scenePhase, initial: true) {
            bookmarks.exchangeWithShareExtension(tags: tasks.allTags.map(\.name))
        }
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
            // A Mac app quits without going to the background first.
            .onReceive(NotificationCenter.default.publisher(for: NSApplication.willTerminateNotification)) { _ in
                tasks.commit()
            }
        #endif
    }
}

extension View {
    /// A Context's first screen shows its title large, in one row with the toolbar so the content
    /// starts higher; pushed screens set their own inline.
    fileprivate func firstScreenTitle() -> some View {
        #if os(iOS)
            toolbarTitleDisplayMode(.inlineLarge)
        #else
            self
        #endif
    }
}

extension ContentView {
    /// The Item shown in front, whichever Context and however it was opened, if any; what the
    /// Command Menu lists as recent.
    private var openedItem: (context: AppContext, id: String)? {
        if let name = gallery.open?.name, let id = gallery.drawings.first(where: { $0.name == name })?.itemID {
            return (.drawings, id)
        }
        if let id = library.open?.id { return (.books, id) }
        return switch navigation.selected {
        case .tasks: tasks.editing.last.map { (.tasks, $0) }
        case .notes: notes.openID.map { (.notes, $0) }
        case .bookmarks: (bookmarks.openID ?? bookmarks.detailsID).map { (.bookmarks, $0) }
        default: nil
        }
    }

    /// The shown Context, Filters list or Filter, as the sidebar's selection.
    private var destination: Binding<TabDestination> {
        let isStacked = sizeClass == .compact
        return Binding(
            get: { TabDestination(selected: navigation.selected, list: tasks.list, isStacked: isStacked) },
            set: { $0.select(in: navigation, tasks: tasks) })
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
        }

        /// The stack of the sidebar's selection. Nothing is pushed on the Filters list: the sidebar always
        /// leads back to it, and opening a Filter there selects that Filter's row.
        @ViewBuilder private func detail(of destination: TabDestination) -> some View {
            switch destination {
            case .filters:
                NavigationStack(path: Binding(get: { [] }, set: { $0.last.map { tasks.list = .filter($0) } })) {
                    root(of: .tasks)
                }
            case .filter(let id):
                NavigationStack { FilterView(id: id) }.id(id)
            case .context(let context):
                NavigationStack(path: path(of: context)) { root(of: context) }.id(context)
            }
        }
    #else
        /// Tasks' first screen, the Filters list, with the Filter shown pushed on it.
        private var tasksStack: some View {
            NavigationStack(path: path(of: .tasks)) { root(of: .tasks) }.paged(by: pager)
        }

        private var tabs: some View {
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
                        Button("New Filter", systemImage: "plus", action: tasks.newFilter)
                            .accessibilityIdentifier("add-filter-sidebar")
                    }
                }
                ForEach(AppContext.allCases.filter { $0 != .tasks }) { context in
                    Tab(value: TabDestination.context(context)) {
                        NavigationStack(path: path(of: context)) { root(of: context) }.paged(by: pager)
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
            .addButtonAccessory()
            .environment(pager)
        }

        /// The Context's tab label; unselected under a Theme, its symbol in the Theme's text colour.
        private func tabLabel(_ context: AppContext) -> some View {
            let isSelected = navigation.selected == context
            let style = UITraitCollection(userInterfaceStyle: colorScheme == .dark ? .dark : .light)
            return context.label(
                color: palette.isThemed && !isSelected ? palette.textColors.text.resolvedColor(with: style) : nil)
        }
    #endif

    /// What is pushed over the Context's first screen: Tasks and, where the editor doesn't fit
    /// beside the list, Notes push by path, Bookmarks too, the others push nothing.
    private func path(of context: AppContext) -> Binding<[String]> {
        switch context {
        case .tasks:
            return Binding(get: { tasks.openFilterPath }, set: { tasks.openFilterPath = $0 })
        case .notes where NotesLayout.pushes(sizeClass):
            return Binding(get: { notes.pushedPath }, set: { notes.pushedPath = $0 })
        case .bookmarks:
            return Binding(get: { bookmarks.pushedPath }, set: { bookmarks.pushedPath = $0 })
        default:
            return .constant([])
        }
    }

    @ViewBuilder private func root(of context: AppContext) -> some View {
        // Drawings and Books have no swipe actions on their items: a swipe switches from anywhere there.
        rootView(of: context).firstScreenTitle()
            .swipeSwitchesContext(onRows: context == .drawings || context == .books).themed()
    }

    @ViewBuilder private func rootView(of context: AppContext) -> some View {
        switch context {
        case .drawings: GalleryView(gallery: gallery).navigationTitle(Text(context.title))
        case .tasks: TasksView()
        case .books: BooksView().navigationTitle(Text(context.title))
        case .notes: NotesView().navigationTitle(Text(context.title))
        case .bookmarks: BookmarksView().navigationTitle(Text(context.title))
        }
    }

    /// Lets Cloud Backing Sync the Gallery's Drawings, and the Gallery tell it
    /// of changes. Not for the temporary stores of UI tests and screenshots.
    private func attachCloudBacking() {
        guard let stateDirectory = gallery.syncStateDirectory else { return }
        gallery.onLocalChange = { [cloud] in cloud.drawingsChanged() }
        cloud.startSyncing(
            drawings: gallery.drawingsDirectory,
            books: LibraryModel.documentsFolder,
            bookmarks: BookmarksModel.documentsFolder,
            tasks: TasksModel.documentsFolder,
            notes: NotesModel.documentsFolder,
            stateDirectory: stateDirectory,
            onChanged: { [gallery] names in gallery.syncDidChange(names) },
            onBooksChanged: { [library] _ in library.syncDidChange() },
            onBookmarksChanged: { [bookmarks] _ in bookmarks.syncDidChange() },
            onTasksChanged: { [tasks] _ in tasks.syncDidChange() },
            onNotesChanged: { [notes] _ in notes.syncDidChange() },
            onThemesChanged: { [themes] _ in themes.reload() })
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
