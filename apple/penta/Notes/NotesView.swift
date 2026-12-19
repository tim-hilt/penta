import CoreTransferable
import SwiftUI
import UniformTypeIdentifiers

/// The Notes Context: the flat list of Notes beside the open Note's editor where there is room
/// (Mac, iPad); on an iPhone the list with each Note pushed over it.
struct NotesView: View {
    @Environment(NotesWindow.self) private var model
    @Environment(\.horizontalSizeClass) private var sizeClass

    var body: some View {
        if NotesLayout.pushes(sizeClass) {
            NotesBrowser(pushes: true)
                .addNoteButton()
                .navigationDestination(for: String.self) { NoteEditor(id: $0).id($0).themed() }
        } else {
            HStack(spacing: 0) {
                NotesBrowser(pushes: false).frame(width: 300)
                Divider()
                if let id = model.openID {
                    NoteEditor(id: id).id(id)
                } else {
                    ContentUnavailableView("No Note Selected", systemImage: "note.text")
                }
            }
            .addNoteButton()
        }
    }
}

enum NotesLayout {
    /// Whether the editor is pushed over the list rather than shown beside it. Then the list has
    /// no selection: a selectable List takes a `NavigationLink(value:)`'s tap as a selection of
    /// the value and pushes nothing.
    static func pushes(_ sizeClass: UserInterfaceSizeClass?) -> Bool { sizeClass == .compact }
}

/// The Notes newest changed first. Copy and Delete in a row's context menu, Delete by swipe, and on
/// the Mac with the Delete key. ⌘F opens the Command Menu, which finds Notes by Title and Body.
private struct NotesBrowser: View {
    @Environment(NotesWindow.self) private var window
    @Environment(NotesModel.self) private var model
    @Environment(\.links) private var links
    /// Whether a row pushes its editor, rather than selecting.
    let pushes: Bool
    @State private var deletingNote: String?

    var body: some View {
        list.accessibilityIdentifier("notes-browser")
    }

    /// The open Note, which another Window may have open: selecting it brings that Window forward instead.
    private var selection: Binding<String?> {
        Binding(
            get: { window.openID },
            set: { id in
                guard let id else {
                    window.openID = nil
                    return
                }
                links.open(.notes, id: id) { window.openID = id }
            })
    }

    private var list: some View {
        List(selection: pushes ? nil : selection) {
            ForEach(window.notes, id: \.id) { note in
                row(id: note.id) { NoteRow(row: note) }
                    .themedRows()
                    // On the row, so the dialog's popover anchors there.
                    .confirmationDialog(
                        "Delete this Note?",
                        isPresented: Binding(
                            get: { deletingNote == note.id }, set: { if !$0 { deletingNote = nil } })
                    ) {
                        Button("Delete", role: .destructive) { model.delete(id: note.id) }
                    }
                    .swipeActions {
                        SwipeAction("Delete", systemImage: "trash", role: .destructive) { delete(note.id) }
                    }
                    .swipeActionRow()
                    .contextMenu {
                        Button("Copy Note", systemImage: "doc.on.doc") { model.copy(id: note.id) }
                        Button("Delete", systemImage: "trash", role: .destructive) { delete(note.id) }
                    }
            }
        }
        .listStyle(.plain)
        .findOpensCommandMenu()
        .pullDownOpensCommandMenu()
        .toolbar {
            if !model.tagsInUse.isEmpty {
                ToolbarItem {
                    Menu("Tag", systemImage: "line.3.horizontal.decrease") {
                        Picker("Tag", selection: Bindable(window).tagFilter) {
                            Text("All Notes").tag(String?.none)
                            ForEach(model.tagsInUse, id: \.self) { Text($0).tag(Optional($0)) }
                        }
                    }
                    .accessibilityIdentifier("note-tag-filter")
                }
            }
        }
        .overlay {
            if window.notes.isEmpty {
                ContentUnavailableView("No Notes", systemImage: "note.text", description: Text("Tap + to write one."))
            }
        }
        #if os(macOS)
            .onDeleteCommand {
                if let id = window.openID { delete(id) }
            }
        #endif
    }

    /// A row of the list: a link where the editor is pushed, else selectable.
    @ViewBuilder
    private func row(id: String, @ViewBuilder content: () -> some View) -> some View {
        if pushes {
            NavigationLink(value: id, label: content).tag(id)
        } else {
            content().tag(id)
        }
    }

    /// A Note with text is only Deleted after asking.
    private func delete(_ id: String) {
        if model.confirmsDelete(id: id) { deletingNote = id } else { model.delete(id: id) }
    }
}

/// The "+" for a new Note.
private struct AddNoteButton: ViewModifier {
    @Environment(NotesWindow.self) private var window

    func body(content: Content) -> some View {
        content.addButton("New Note", identifier: "add-note") { window.add() }
    }
}

extension View {
    fileprivate func addNoteButton() -> some View { modifier(AddNoteButton()) }
}

/// A Note in the list: its Title formatted, or the Body's first line, or "New Note", and its Tags.
private struct NoteRow: View {
    let row: ListedNote

    var body: some View {
        VStack(alignment: .leading, spacing: 2) {
            if !row.title.isEmpty {
                Text(AttributedString(title: row.title, links: .clickable)).tint(.primary)
                if !row.preview.isEmpty {
                    Text(AttributedString(title: row.preview, links: .plain)).lineLimit(1).font(.subheadline)
                        .foregroundStyle(.secondary)
                }
            } else if !row.preview.isEmpty {
                Text(AttributedString(title: row.preview, links: .plain)).lineLimit(1)
            } else {
                Text("New Note").foregroundStyle(.secondary)
            }
            if !row.tags.isEmpty {
                TagPills(tags: row.tags)
                    .font(.caption)
            }
        }
    }
}

/// The Title and Body of one Note, saved as typed. A Note the Command Menu found by its Body opens
/// scrolled to the match, selected.
private struct NoteEditor: View {
    @Environment(NotesWindow.self) private var window
    @Environment(NotesModel.self) private var model
    @Environment(TasksModel.self) private var tasks
    let id: String
    @State private var title = ""
    @State private var tags: [String] = []
    @State private var isPickingTags = false
    @State private var text = ""
    /// The Note is read; what is typed before is no edit.
    @State private var isLoaded = false
    /// The first match of what the Command Menu found, in the Body; nil once shown.
    @State private var reveal: NSRange?

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 12) {
                TitleField(text: $title, autofocus: window.newID == id)
                TagsRow(tags: tags) { isPickingTags = true }
                MarkdownEditor(
                    text: $text, placeholder: "Note", attachments: window.attachments(for: id), reveal: $reveal
                )
                .accessibilityIdentifier("note-body")
            }
            .padding()
        }
        .onAppear {
            guard !isLoaded, let note = model.note(id: id) else { return }
            (title, text, tags) = (note.title, note.body, note.tags)
            isLoaded = true
            revealMatch()
        }
        .onChange(of: window.revealing?.id) { revealMatch() }
        .onChange(of: title) { save() }
        .onChange(of: text) { save() }
        // Sync may have merged another Device's edits in: shown, the next keystroke keeps them.
        .onChange(of: model.syncs) {
            guard isLoaded, let note = model.note(id: id) else { return }
            if note.title != title { title = note.title }
            if note.body != text { text = note.body }
            tags = note.tags
        }
        .sheet(isPresented: $isPickingTags) {
            TagPicker(selected: tags) {
                model.setTags($0, of: id)
                tags = model.note(id: id)?.tags ?? tags
                tasks.refreshTags()
                isPickingTags = false
            }
        }
        .toolbar {
            ToolbarItem(placement: .primaryAction) {
                Menu("More", systemImage: "ellipsis.circle") {
                    Button("Copy Note", systemImage: "doc.on.doc") { model.copy(id: id) }
                }
            }
        }
        #if os(iOS)
            .navigationBarTitleDisplayMode(.inline)
        #endif
    }

    /// Scrolls to what the Command Menu found, if it is in the Body.
    private func revealMatch() {
        guard isLoaded, let query = window.takeRevealing(in: id), let found = firstMatch(text: text, query: query)
        else {
            return
        }
        reveal = NSRange(found.start, found.end)
    }

    private func save() {
        guard isLoaded else { return }
        model.save(id: id, title: title, body: text)
    }
}
