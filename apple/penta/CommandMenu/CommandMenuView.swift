import SwiftUI

/// The Command Menu as a floating panel over a dimmed window, or on an iPhone (compact width) a full-screen
/// layer with the field and a Close button floating at the bottom, as the system's search bar: a Quick Add field
/// and the Commands and Items found as it is typed. Opens empty, with the field focused; Escape, a click
/// outside the panel, Close or ⌘K close it, Return or a click on a row runs it, ⌘Return (in the Go menu) adds the text as a Task
/// whatever is selected. It only draws and forwards; `CommandMenuModel`, `CommandRunner` and the core hold the rules.
struct CommandMenuView: View {
    @State private var model: CommandMenuModel
    @Environment(ThemeStore.self) private var themes
    @Environment(\.palette) private var palette
    @Environment(\.horizontalSizeClass) private var sizeClass
    /// Runs a row, given the field it was picked from; the menu is closed afterwards.
    let onRun: (CommandRow, TaskQuickAdd) -> Void
    /// Adds the field's text as a Task; the menu is closed afterwards.
    let onAddTask: (TaskQuickAdd) -> Void
    /// Counts the asks to do so from the Go menu (⌘Return).
    let taskAsks: Int
    let onClose: () -> Void
    /// The rows' height, so that the list is no taller than they are.
    @State private var rowsHeight: CGFloat = 0

    /// `-UITestingCommandMenuQuery=<text>` (used by `make screenshot SCREEN=menu`) types `text` at launch.
    private static let launchQuery = ProcessInfo.processInfo.arguments
        .first { $0.hasPrefix("-UITestingCommandMenuQuery=") }
        .map { String($0.dropFirst("-UITestingCommandMenuQuery=".count)) }

    /// `makeModel` is called once, when the menu opens.
    init(
        makeModel: @autoclosure @escaping () -> CommandMenuModel,
        onRun: @escaping (CommandRow, TaskQuickAdd) -> Void, onAddTask: @escaping (TaskQuickAdd) -> Void,
        taskAsks: Int, onClose: @escaping () -> Void
    ) {
        _model = State(wrappedValue: makeModel())
        self.onRun = onRun
        self.onAddTask = onAddTask
        self.taskAsks = taskAsks
        self.onClose = onClose
    }

    private var isFullScreen: Bool { sizeClass == .compact }

    var body: some View {
        ZStack(alignment: .top) {
            if !isFullScreen {
                Color.black.opacity(0.25)
                    .ignoresSafeArea()
                    .onTapGesture(perform: onClose)
                    .accessibilityHidden(true)
            } else {
                palette.island.ignoresSafeArea()
            }
            Group {
                #if os(iOS)
                    if isFullScreen { phoneLayout } else { panelLayout }
                #else
                    panelLayout
                #endif
            }
            .frame(maxWidth: isFullScreen ? .infinity : 600)
            // A colour, not `.background`: in a sheet that is the sheet's see-through glass.
            .background(palette.island, in: .rect(cornerRadius: isFullScreen ? 0 : 12))
            .shadow(color: .black.opacity(isFullScreen ? 0 : 0.3), radius: 20, y: 8)
            .padding(.horizontal, isFullScreen ? 0 : 16)
            .padding(.top, isFullScreen ? 0 : 80)
            .onKeyPress(.downArrow) { move(by: 1) }
            .onKeyPress(.upArrow) { move(by: -1) }
            // Escape: on the Mac the exit command; on an iPad's keyboard the shortcut of a hidden button.
            #if os(macOS)
                .onExitCommand(perform: onClose)
            #else
                .background {
                    Button("Close", action: onClose).keyboardShortcut(.cancelAction).opacity(0).accessibilityHidden(
                        true)
                }
            #endif
            .accessibilityElement(children: .contain)
            .accessibilityAddTraits(.isModal)
        }
        .onChange(of: taskAsks) { onAddTask(model.field) }
        .onAppear {
            if let query = Self.launchQuery { model.type(query) }
            // An empty field already offers the creation Command of the Context.
            model.fieldChanged()
        }
        // A Theme or Appearance row shows its look while selected; closing brings the kept one back.
        .onChange(of: model.previewed, initial: true) { themes.previewedLook = model.previewed }
        .onDisappear {
            model.cancel()
            themes.previewedLook = nil
        }
        .onChange(of: model.isSearching) {
            if !model.isSearching { announceCount() }
        }
    }

    /// The field on top, the results below it.
    private var panelLayout: some View {
        VStack(spacing: 0) {
            field.font(.title3).padding(12)
            if !model.rows.isEmpty {
                Divider()
                results
            }
            #if os(iOS)
                TagChoiceBar()
            #endif
        }
    }

    #if os(iOS)
        /// The results fill the screen and scroll under the field, which floats above the keyboard in a
        /// glass capsule with a round Close button, as the system's search bar does.
        private var phoneLayout: some View {
            Group {
                if model.rows.isEmpty { Color.clear } else { results }
            }
            .scrollDismissesKeyboard(.interactively)
            .safeAreaInset(edge: .bottom, spacing: 0) {
                VStack(spacing: 0) {
                    TagChoiceBar()
                    GlassEffectContainer {
                        HStack(spacing: 10) {
                            field
                                .padding(.horizontal, 16)
                                .frame(minHeight: 48)
                                .glassEffect(.regular.interactive(), in: .capsule)
                            // The full-screen layer has no outside to tap. Not "Cancel": XCUITest takes the
                            // modal menu for an alert and taps its Cancel button before each key a UI test types.
                            Button(action: onClose) {
                                Image(systemName: "xmark").font(.body.weight(.medium)).frame(width: 48, height: 48)
                            }
                            .buttonStyle(.plain)
                            .glassEffect(.regular.interactive(), in: .circle)
                            .accessibilityLabel("Close")
                            .accessibilityIdentifier("command-menu-close")
                        }
                    }
                    .padding(.horizontal, 16)
                    .padding(.vertical, 8)
                }
            }
        }
    #endif

    private var field: some View {
        HStack(spacing: 8) {
            Image(systemName: "magnifyingglass").foregroundStyle(.secondary)
            QuickAddField(
                quickAdd: model.field, title: $model.title, revision: model.revision,
                placeholder: "Search or run…", onShortcutsChange: model.fieldChanged, onSubmit: runSelected
            )
            // The editor takes all the height it is offered; the field is one line, wrapping as it must.
            .fixedSize(horizontal: false, vertical: true)
            .accessibilityIdentifier("command-menu-field")
        }
    }

    private var results: some View {
        ScrollViewReader { proxy in
            ScrollView {
                LazyVStack(spacing: 0) {
                    ForEach(Array(model.rows.enumerated()), id: \.offset) { index, row in
                        Button {
                            tap(index, row)
                        } label: {
                            CommandRowView(row: row, isSelected: index == model.selection)
                        }
                        .buttonStyle(.plain)
                        .id(index)
                    }
                }
                .padding(6)
                .onGeometryChange(for: CGFloat.self, of: { $0.size.height }) { rowsHeight = $0 }
            }
            .frame(height: isFullScreen ? nil : min(rowsHeight, 400))
            .onChange(of: model.selection) { proxy.scrollTo(model.selection) }
            .accessibilityIdentifier("command-menu-results")
        }
    }

    private func move(by offset: Int) -> KeyPress.Result {
        model.moveSelection(by: offset)
        return .handled
    }

    /// A click runs the row; a touch on a Theme or Appearance first previews it, a second keeps it.
    private func tap(_ index: Int, _ row: CommandRow) {
        #if os(iOS)
            if let row = model.tap(index) { onRun(row, model.field) }
        #else
            onRun(row, model.field)
        #endif
    }

    private func runSelected() {
        if let row = model.selectedRow { onRun(row, model.field) }
    }

    private func announceCount() {
        guard !model.title.isEmpty else { return }
        let count = model.rows.count
        AccessibilityNotification.Announcement(
            count == 0 ? String(localized: "No results") : String(localized: "\(count) results")
        ).post()
    }
}

/// One row, tinted while selected: a Command with its symbol and name, or an Item found.
private struct CommandRowView: View {
    let row: CommandRow
    let isSelected: Bool

    var body: some View {
        Group {
            switch row {
            case .item(let item): CommandItemRow(item: item)
            case .command(let action, let label, let current):
                HStack(spacing: 10) {
                    Image(systemName: action.symbol).frame(width: 22).foregroundStyle(.secondary)
                    Text(label).lineLimit(1)
                    Spacer(minLength: 0)
                    if current { Image(systemName: "checkmark").foregroundStyle(.secondary) }
                }
                .accessibilityElement(children: .ignore)
                .accessibilityLabel(Text(label))
                .accessibilityValue(current ? Text("Current") : Text(verbatim: ""))
            }
        }
        .padding(.horizontal, 8)
        .padding(.vertical, 6)
        .background(.tint.opacity(isSelected ? 0.2 : 0), in: .rect(cornerRadius: 8))
        .contentShape(.rect)
        .accessibilityAddTraits(isSelected ? .isSelected : [])
    }
}

extension CommandAction {
    fileprivate var symbol: String {
        switch self {
        case .newTask: AppContext.tasks.symbol
        case .newNote: AppContext.notes.symbol
        case .newDrawing: AppContext.drawings.symbol
        case .saveBookmark: AppContext.bookmarks.symbol
        case .importBook: "square.and.arrow.down"
        case .openFile: "folder"
        case .importFile: "square.and.arrow.down"
        case .saveAs: "folder.badge.plus"
        case .saveACopy: "square.and.arrow.down"
        case .goTo: "arrow.right"
        case .settings: "gearshape"
        case .filter: "line.3.horizontal.decrease"
        case .theme: "paintpalette"
        case .appearance: "circle.lefthalf.filled"
        }
    }
}

/// One Item found: its Context's symbol, Title, Priority and Tags, and a line of the text it matched in.
private struct CommandItemRow: View {
    let item: CommandItem

    var body: some View {
        let title = item.title.isEmpty ? String(localized: "Untitled") : item.title
        HStack(alignment: .top, spacing: 10) {
            Image(systemName: item.context.appContext.symbol)
                .frame(width: 22)
                .foregroundStyle(.secondary)
            VStack(alignment: .leading, spacing: 2) {
                HStack(spacing: 6) {
                    Text(title).lineLimit(1)
                    if item.priority > 0 && item.priority < 4 {
                        Image(systemName: "flag.fill")
                            .foregroundStyle(ListedTask.color(ofPriority: item.priority))
                            .imageScale(.small)
                    }
                    TagPills(tags: item.tags)
                }
                if !item.snippet.isEmpty {
                    Text(
                        AttributedString(
                            snippet: item.snippet, matchedStart: item.matchedStart, matchedEnd: item.matchedEnd)
                    )
                    .font(.subheadline)
                    .foregroundStyle(.secondary)
                    .lineLimit(1)
                }
            }
            Spacer(minLength: 0)
        }
        .accessibilityElement(children: .ignore)
        .accessibilityLabel(Text("\(String(localized: item.context.kind)), \(title)"))
        .accessibilityValue(Text(item.snippet))
    }
}

/// The Command Menu over the window, or over the content it is attached to (a sheet): shown while
/// `AppNavigation.isShowingCommandMenu`, unless `isCovered` by a sheet that shows it. A fresh menu
/// each time it opens, so that it is empty. Also shows the confirmation of a Command that ran.
private struct CommandMenuLayer: ViewModifier {
    let isCovered: Bool
    @Environment(AppNavigation.self) private var navigation
    @Environment(DrawingsModel.self) private var drawings
    @Environment(DrawingsWindow.self) private var drawingsWindow
    @Environment(LibraryModel.self) private var library
    @Environment(TasksModel.self) private var tasks
    @Environment(TasksWindow.self) private var tasksWindow
    @Environment(NotesModel.self) private var notes
    @Environment(NotesWindow.self) private var notesWindow
    @Environment(LibraryWindow.self) private var libraryWindow
    @Environment(BookmarksWindow.self) private var bookmarksWindow
    @Environment(BookmarksModel.self) private var bookmarks
    @Environment(ThemeStore.self) private var themes
    @Environment(\.openItems) private var openItems
    @AppStorage(Theme.key, store: .look) private var theme = ""
    @AppStorage(Appearance.key, store: .look) private var appearance = Appearance.system
    #if os(macOS)
        @Environment(\.openSettings) private var openSettings
    #endif

    private var runner: CommandRunner {
        CommandRunner(
            links: AppLinks(
                navigation: navigation, drawings: drawingsWindow, books: libraryWindow, tasks: tasksWindow,
                notes: notesWindow,
                bookmarks: bookmarksWindow, openItems: openItems),
            openSettings: {
                #if os(macOS)
                    openSettings()
                #else
                    navigation.isShowingSettings = true
                #endif
            })
    }

    func body(content: Content) -> some View {
        content
            .overlay {
                if navigation.isShowingCommandMenu && !isCovered {
                    CommandMenuView(
                        makeModel: CommandMenuModel(
                            tasks: tasks.store, notes: notes.store, bookmarks: bookmarks.store,
                            drawings: drawings.commandDrawings, books: library.commandBooks,
                            from: navigation.selected, clipboard: Clipboard.address,
                            themes: themes.all, theme: themes.find(theme)?.id ?? Theme.penta.id,
                            appearance: appearance, recent: RecentItems().items,
                            drawingOpen: drawingsWindow.open != nil),
                        onRun: { row, field in
                            navigation.isShowingCommandMenu = false
                            switch row {
                            case .item(let item): runner.open(item)
                            case .command(let action, _, _): runner.run(action, field: field)
                            }
                        },
                        onAddTask: { field in
                            guard !field.title().isEmpty else { return }
                            navigation.isShowingCommandMenu = false
                            runner.addTask(from: field)
                        },
                        taskAsks: navigation.taskAsks,
                        onClose: { navigation.isShowingCommandMenu = false })
                }
            }
            .overlay(alignment: .bottom) {
                if let text = navigation.confirmation {
                    Text(text)
                        .padding(.horizontal, 16).padding(.vertical, 10)
                        .background(.regularMaterial, in: .capsule)
                        .padding(.bottom, 24)
                        .transition(.opacity)
                        .allowsHitTesting(false)
                        .accessibilityIdentifier("confirmation")
                }
            }
            .animation(.default, value: navigation.confirmation)
    }
}

/// The web address on the clipboard, if it holds one. Read when the menu opens.
private enum Clipboard {
    static var address: String {
        #if os(macOS)
            NSPasteboard.general.string(forType: .string) ?? ""
        #else
            // Asking what it holds first leaves out the system's paste prompt when it holds no link.
            UIPasteboard.general.hasURLs ? UIPasteboard.general.url?.absoluteString ?? "" : ""
        #endif
    }
}

extension View {
    /// Lets the Command Menu show over this view; for the window and for a sheet, which covers it.
    /// `isCovered`: a sheet with its own layer is over this view, which then shows no menu.
    func commandMenuLayer(isCovered: Bool = false) -> some View {
        modifier(CommandMenuLayer(isCovered: isCovered))
    }
}
