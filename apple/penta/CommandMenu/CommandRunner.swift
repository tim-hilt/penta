import Foundation

/// Runs what a Command row of the Command Menu says, through the models of the Contexts: the
/// menu only picks, the Contexts do the work. A Command that makes an Item goes to its Context
/// first, from wherever the user is (a Drawing, the Reader and a Task sheet included).
@MainActor
struct CommandRunner {
    let links: AppLinks
    /// Where the Device keeps its Theme and Appearance.
    var settings: UserDefaults = .look
    /// Opens Settings: a sheet on iPhone and iPad, a window on the Mac.
    let openSettings: () -> Void

    /// `field` is what was typed, with its Shortcuts.
    func run(_ action: CommandAction, field: TaskQuickAdd) {
        switch action {
        case .newTask(let title):
            // A Command found by its name has no text of its own: an empty field opens the sheet.
            if title.isEmpty { openNewTaskSheet() } else { addTask(from: field) }
        case .newNote(let title):
            go(to: .notes)
            links.notes.add()
            if !title.isEmpty, let id = links.notes.openID { links.notes.model.save(id: id, title: title, body: "") }
        case .newDrawing(let name):
            go(to: .drawings)
            links.drawings.createDrawing(named: name)
        case .saveBookmark(let address):
            Task { await saveBookmark(address) }
        case .importBook:
            go(to: .books)
            links.books.isChoosingFiles = true
        case .openFile:
            go(to: .drawings)
            links.drawings.picking = .open
        case .importFile:
            go(to: .drawings)
            links.drawings.picking = .importCopy
        case .saveAs:
            if links.drawings.open != nil { links.drawings.picking = .saveAs }
        case .saveACopy:
            if links.drawings.open != nil { links.drawings.picking = .saveACopy }
        case .goTo(let context):
            go(to: context.appContext)
        case .settings:
            openSettings()
        case .filter(let id):
            go(to: .tasks)
            links.tasks.list = .filter(id)
        case .theme(let id):
            settings.set(id, forKey: Theme.key)
        case .appearance(let appearance):
            settings.set(appearance.appearance.rawValue, forKey: Appearance.key)
        }
    }

    /// Opens the Item found. A Note found by its Body opens scrolled to the match.
    func open(_ item: CommandItem) {
        let snippet = Array(item.snippet.utf16)
        if item.context == .notes, item.matchedStart < item.matchedEnd, Int(item.matchedEnd) <= snippet.count {
            let matched = snippet[Int(item.matchedStart)..<Int(item.matchedEnd)]
            links.notes.revealing = (item.id, String(decoding: matched, as: UTF16.self))
        }
        links.follow(item.link)
    }

    /// Adds the Task the field describes, with its Priority and Tags, where the user is, and
    /// confirms. Nothing happens for an empty Title.
    func addTask(from field: TaskQuickAdd) {
        let isAdded = links.tasks.model.add(field, description: "", priority: 4, tags: [])
        if isAdded { links.navigation.confirm(String(localized: "Task added")) }
    }

    private func openNewTaskSheet() {
        go(to: .tasks)
        links.tasks.isAddingTask = true
    }

    private func go(to context: AppContext) {
        links.follow(URL(string: "penta://\(context.rawValue)")!)
    }

    /// Saves the page at `address`, with its Article if it reads like one, and confirms; an
    /// Address Saved already opens its Bookmark instead.
    func saveBookmark(_ address: String) async {
        let bookmarks = links.bookmarks.model
        switch await bookmarks.prepare(address) {
        case .invalid:
            break
        case .existing(let bookmark):
            links.follow(URL(string: "penta://bookmarks/\(bookmark.id)")!)
        case .draft(let draft):
            let saved = bookmarks.save(draft, title: "", keepsArticle: draft.article.readsLikeArticle)
            if saved != nil { links.navigation.confirm(String(localized: "Bookmark saved")) }
        }
    }
}
