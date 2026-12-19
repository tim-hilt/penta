import Foundation

/// What a tab of the window stands for. An iPhone, or a narrow window, has one tab per Context, Tasks
/// with its own stack of lists; in the sidebar the Tasks section has a tab for the Filters list and
/// one for each Filter.
enum TabDestination: Hashable {
    case context(AppContext)
    case filters
    case filter(String)

    /// The tab that shows the app's current state; `isStacked` where Tasks is one tab.
    init(selected: AppContext, list: TasksList, isStacked: Bool) {
        switch (selected, list) {
        case (.tasks, .filters) where !isStacked: self = .filters
        case (.tasks, .filter(let id)) where !isStacked: self = .filter(id)
        default: self = .context(selected)
        }
    }

    /// Makes the app show this tab: a Tasks list's tab selects Tasks and the list, a Context's
    /// leaves the Tasks list as it is.
    @MainActor func select(in navigation: AppNavigation, tasks: TasksWindow) {
        switch self {
        case .context(let context): navigation.selected = context
        case .filters: show(.filters, in: navigation, tasks: tasks)
        case .filter(let id): show(.filter(id), in: navigation, tasks: tasks)
        }
    }

    @MainActor private func show(_ list: TasksList, in navigation: AppNavigation, tasks: TasksWindow) {
        navigation.selected = .tasks
        tasks.list = list
    }
}
