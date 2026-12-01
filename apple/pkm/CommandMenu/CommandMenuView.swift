import SwiftUI

/// The Command Menu as a floating panel over a dimmed window: a field and the Items found as it
/// is typed. Opens empty, with the field focused; Escape, a click outside or ⌘K close it, Return
/// or a click on a row opens the Item through its `pkm://` link. It only draws and forwards;
/// `CommandMenuModel` and the core hold the rules.
struct CommandMenuView: View {
    @State private var model: CommandMenuModel
    /// Follows the link of the Item to open; the menu is closed afterwards.
    let onOpen: (URL) -> Void
    let onClose: () -> Void
    @FocusState private var isFocused: Bool
    /// The rows' height, so that the list is no taller than they are.
    @State private var rowsHeight: CGFloat = 0

    /// `-UITestingCommandMenuQuery=<text>` (used by `make screenshot SCREEN=menu`) types `text` at launch.
    private static let launchQuery = ProcessInfo.processInfo.arguments
        .first { $0.hasPrefix("-UITestingCommandMenuQuery=") }
        .map { String($0.dropFirst("-UITestingCommandMenuQuery=".count)) }

    init(model: CommandMenuModel, onOpen: @escaping (URL) -> Void, onClose: @escaping () -> Void) {
        _model = State(initialValue: model)
        self.onOpen = onOpen
        self.onClose = onClose
    }

    var body: some View {
        ZStack(alignment: .top) {
            Color.black.opacity(0.25)
                .ignoresSafeArea()
                .onTapGesture(perform: onClose)
                .accessibilityHidden(true)
            VStack(spacing: 0) {
                field
                if !model.items.isEmpty {
                    Divider()
                    results
                }
            }
            .frame(maxWidth: 600)
            .background(.background, in: .rect(cornerRadius: 12))
            .shadow(color: .black.opacity(0.3), radius: 20, y: 8)
            .padding(.horizontal, 16)
            .padding(.top, 80)
            // Escape: on the Mac the exit command; on an iPad's keyboard the shortcut of a Cancel button.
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
        .onAppear {
            isFocused = true
            if let query = Self.launchQuery { model.query = query }
        }
        .onDisappear { model.cancel() }
        .onChange(of: model.isSearching) {
            if !model.isSearching { announceCount() }
        }
    }

    private var field: some View {
        HStack(spacing: 8) {
            Image(systemName: "magnifyingglass").foregroundStyle(.secondary)
            TextField("Search or run…", text: $model.query)
                .textFieldStyle(.plain)
                .font(.title3)
                .focused($isFocused)
                .autocorrectionDisabled()
                #if os(iOS)
                    .textInputAutocapitalization(.never)
                #endif
                .onSubmit(openSelected)
                .onKeyPress(.downArrow) { move(by: 1) }
                .onKeyPress(.upArrow) { move(by: -1) }
                .accessibilityIdentifier("command-menu-field")
        }
        .padding(12)
    }

    private var results: some View {
        ScrollViewReader { proxy in
            ScrollView {
                LazyVStack(spacing: 0) {
                    ForEach(Array(model.items.enumerated()), id: \.offset) { index, item in
                        Button {
                            open(item)
                        } label: {
                            CommandItemRow(item: item, isSelected: index == model.selection)
                        }
                        .buttonStyle(.plain)
                        .id(index)
                    }
                }
                .padding(6)
                .onGeometryChange(for: CGFloat.self, of: { $0.size.height }) { rowsHeight = $0 }
            }
            .frame(height: min(rowsHeight, 400))
            .onChange(of: model.selection) { proxy.scrollTo(model.selection) }
            .accessibilityIdentifier("command-menu-results")
        }
    }

    private func move(by offset: Int) -> KeyPress.Result {
        model.moveSelection(by: offset)
        return .handled
    }

    private func openSelected() {
        if let item = model.selectedItem { open(item) }
    }

    private func open(_ item: CommandItem) {
        onOpen(item.link)
    }

    private func announceCount() {
        guard !model.query.isEmpty else { return }
        let count = model.items.count
        AccessibilityNotification.Announcement(
            count == 0 ? String(localized: "No results") : String(localized: "\(count) results")
        ).post()
    }
}

/// One Item found: its Context's symbol, Title, Priority and Tags, and a line of the text it matched in.
private struct CommandItemRow: View {
    let item: CommandItem
    let isSelected: Bool

    var body: some View {
        HStack(alignment: .top, spacing: 10) {
            Image(systemName: item.context.appContext.symbol)
                .frame(width: 22)
                .foregroundStyle(.secondary)
            VStack(alignment: .leading, spacing: 2) {
                HStack(spacing: 6) {
                    Text(item.title.isEmpty ? String(localized: "Untitled") : item.title).lineLimit(1)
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
        .padding(.horizontal, 8)
        .padding(.vertical, 6)
        .background(isSelected ? Color.accentColor.opacity(0.2) : .clear, in: .rect(cornerRadius: 8))
        .contentShape(.rect)
        .accessibilityElement(children: .ignore)
        .accessibilityLabel(Text("\(String(localized: item.context.kind)), \(item.title)"))
        .accessibilityValue(Text(item.snippet))
        .accessibilityAddTraits(isSelected ? .isSelected : [])
    }
}

/// The Command Menu over the window, or over the content it is attached to (a sheet): shown while
/// `AppNavigation.isShowingCommandMenu`. A fresh menu each time it opens, so that it is empty.
private struct CommandMenuLayer: ViewModifier {
    @Environment(AppNavigation.self) private var navigation
    @Environment(Gallery.self) private var gallery
    @Environment(LibraryModel.self) private var library
    @Environment(TasksModel.self) private var tasks
    @Environment(NotesModel.self) private var notes
    @Environment(BookmarksModel.self) private var bookmarks

    func body(content: Content) -> some View {
        content.overlay {
            if navigation.isShowingCommandMenu {
                CommandMenuView(
                    model: CommandMenuModel(
                        tasks: tasks.store, notes: notes.store, bookmarks: bookmarks.store,
                        drawings: gallery.commandDrawings, from: navigation.selected),
                    onOpen: { url in
                        navigation.isShowingCommandMenu = false
                        AppLinks(
                            navigation: navigation, gallery: gallery, library: library, tasks: tasks, notes: notes,
                            bookmarks: bookmarks
                        ).follow(url)
                    },
                    onClose: { navigation.isShowingCommandMenu = false })
            }
        }
    }
}

extension View {
    /// Lets the Command Menu show over this view; for the window and for a sheet, which covers it.
    func commandMenuLayer() -> some View { modifier(CommandMenuLayer()) }
}
