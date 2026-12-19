import SwiftUI

/// A Context's whole tab content, for any host: its stack of pushed screens on the Context's path,
/// the first screen with its title and the Theme. It reports its "+" as the
/// Context's (`AddButtons`).
struct ContextRoot: View {
    let context: AppContext
    @Environment(TasksWindow.self) private var tasks
    @Environment(NotesWindow.self) private var notes
    @Environment(BookmarksWindow.self) private var bookmarks
    @Environment(\.horizontalSizeClass) private var sizeClass
    @Environment(\.links) private var links

    var body: some View {
        // On the stack, not the first screen: the pushed screens report their "+" for this Context too.
        NavigationStack(path: path) { ContextFirstScreen(context: context) }
            .environment(\.addButtonContext, context)
    }

    /// What is pushed over the Context's first screen; nothing for Notes where the editor fits beside the list.
    /// An Item another Window has open isn't pushed: that Window comes to the front (Tasks push a Filter, no Item).
    private var path: Binding<[String]> {
        if context == .notes && !NotesLayout.pushes(sizeClass) { return .constant([]) }
        let path = context.pushedPath(tasks: tasks, notes: notes, bookmarks: bookmarks)
        guard context != .tasks else { return path }
        return Binding(
            get: { path.wrappedValue },
            set: { new in
                guard let id = new.last, !path.wrappedValue.contains(id) else {
                    path.wrappedValue = new
                    return
                }
                links.open(context, id: id) { path.wrappedValue = new }
            })
    }
}

extension AppContext {
    /// What is pushed over the Context's first screen, as its model keeps it: a Filter over Tasks' Filters
    /// list, a Note over Notes', a Bookmark's Reader over Bookmarks'; Drawings and Books push nothing.
    @MainActor func pushedPath(tasks: TasksWindow, notes: NotesWindow, bookmarks: BookmarksWindow) -> Binding<[String]>
    {
        switch self {
        case .tasks: Binding(get: { tasks.openFilterPath }, set: { tasks.openFilterPath = $0 })
        case .notes: Binding(get: { notes.pushedPath }, set: { notes.pushedPath = $0 })
        case .bookmarks: Binding(get: { bookmarks.pushedPath }, set: { bookmarks.pushedPath = $0 })
        case .drawings, .books: .constant([])
        }
    }
}

/// A Context's first screen, themed. On its own it is the root of a stack that is not the Context's own
/// (the Mac's Filters list).
struct ContextFirstScreen: View {
    let context: AppContext

    var body: some View {
        screen.firstScreenTitle().themed()
    }

    @ViewBuilder private var screen: some View {
        switch context {
        case .drawings: GalleryView().navigationTitle(Text(context.title))
        case .tasks: TasksView()
        case .books: BooksView().navigationTitle(Text(context.title))
        case .notes: NotesView().navigationTitle(Text(context.title))
        case .bookmarks: BookmarksView().navigationTitle(Text(context.title))
        }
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
