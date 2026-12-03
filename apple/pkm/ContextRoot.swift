import SwiftUI

/// A Context's whole tab content, for any host: its stack of pushed screens on the Context's path,
/// the first screen with its title, the Context swipe and the Theme. It reports its "+" as the
/// Context's (`AddButtons`).
struct ContextRoot: View {
    let context: AppContext
    let gallery: Gallery
    @Environment(TasksModel.self) private var tasks
    @Environment(NotesModel.self) private var notes
    @Environment(BookmarksModel.self) private var bookmarks
    @Environment(\.horizontalSizeClass) private var sizeClass
    #if os(iOS)
        @Environment(ContextPager.self) private var pager
    #endif

    var body: some View {
        // On the stack, not the first screen: the pushed screens report their "+" for this Context too.
        let stack = NavigationStack(path: path) { ContextFirstScreen(context: context, gallery: gallery) }
            .environment(\.addButtonContext, context)
        #if os(iOS)
            stack.paged(by: pager)
        #else
            stack
        #endif
    }

    /// What is pushed over the Context's first screen: Tasks and, where the editor doesn't fit
    /// beside the list, Notes push by path, Bookmarks too, the others push nothing.
    private var path: Binding<[String]> {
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
}

/// A Context's first screen, themed. On its own it is the root of a stack that is not the Context's own
/// (the Mac's Filters list).
struct ContextFirstScreen: View {
    let context: AppContext
    let gallery: Gallery

    var body: some View {
        // Drawings and Books have no swipe actions on their items: a swipe switches from anywhere there.
        screen.firstScreenTitle()
            .swipeSwitchesContext(onRows: context == .drawings || context == .books).themed()
    }

    @ViewBuilder private var screen: some View {
        switch context {
        case .drawings: GalleryView(gallery: gallery).navigationTitle(Text(context.title))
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
