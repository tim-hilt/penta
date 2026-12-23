#if os(macOS)
    import SwiftUI

    /// A Mac's sidebar, as in Mail: the Tasks section first, with the Filters list (how many Filters) and
    /// the foldable Filters (how many Tasks each matches), then the other Contexts.
    struct ContextsSidebar: View {
        @Environment(TasksModel.self) private var tasks
        @Environment(TasksWindow.self) private var window
        @Environment(AppNavigation.self) private var navigation
        @Binding var selection: TabDestination
        /// Unfolded at every launch; not stored.
        @State private var showsFilters = true

        var body: some View {
            List(selection: Binding(get: { selection }, set: { $0.map { selection = $0 } })) {
                Section {
                    Label("Filter List", systemImage: "list.bullet")
                        .badge(tasks.filters.count)
                        .tag(TabDestination.filters)
                    DisclosureGroup(isExpanded: $showsFilters) {
                        ForEach(tasks.filters) { filter in
                            Label(filter.title, systemImage: "line.3.horizontal.decrease")
                                // Nothing at 0.
                                .badge(Int(filter.matches))
                                .tag(TabDestination.filter(filter.id))
                                .contextMenu { FilterMenu(filter: filter, window: window) }
                        }
                    } label: {
                        Label("Filters", systemImage: "line.3.horizontal.decrease.circle")
                    }
                } header: {
                    TasksHeader(isTasksSelected: !isContext)
                }
                Section {
                    ForEach(AppContext.allCases.filter { $0 != .tasks }) { context in
                        context.label.tag(TabDestination.context(context))
                    }
                }
            }
            .safeAreaInset(edge: .top) {
                CommandMenuField(navigation: navigation).padding(.horizontal, 12).padding(.top, 4)
            }
        }

        private var isContext: Bool {
            if case .context = selection { true } else { false }
        }
    }

    /// "Tasks", with a "+" for a new Filter on hover or while Tasks is selected.
    private struct TasksHeader: View {
        @Environment(TasksWindow.self) private var tasks
        let isTasksSelected: Bool
        @State private var isHovered = false

        var body: some View {
            HStack {
                Text(AppContext.tasks.title)
                Spacer()
                Button("New Filter", systemImage: "plus", action: tasks.newFilter)
                    .labelStyle(.iconOnly)
                    .buttonStyle(.borderless)
                    .opacity(isHovered || isTasksSelected ? 1 : 0)
                    .accessibilityIdentifier("add-filter-sidebar")
            }
            .onHover { isHovered = $0 }
        }
    }
#endif
