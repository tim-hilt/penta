import Foundation
import Observation
import SwiftUI

/// What one Window shows: the selected Context, whether Settings is
/// open over it, and whether an Item of it fills the Window. Each Window creates its own (`ContentView`)
/// and publishes it as the focused scene value `\.navigation`, which the menu commands act on. The selected
/// Context is the last one switched to in any Window, remembered per Device; Tasks on the first launch.
@MainActor @Observable
final class AppNavigation {
    /// The Context shown; changing it is remembered.
    var selected: AppContext {
        didSet { defaults?.set(selected.rawValue, forKey: Self.lastContextKey) }
    }

    /// Whether an Item (an open Drawing) fills the window.
    var isItemOpen = false

    /// Whether the Settings sheet is open over the Context (iPhone and iPad).
    var isShowingSettings = false

    /// Whether the Command Menu is open over the window.
    var isShowingCommandMenu = false

    /// Counts the asks of the Go menu's ⌘Return to add the Command Menu's text as a Task.
    private(set) var taskAsks = 0

    /// Asks the open Command Menu to add what is typed as a Task.
    func addTypedTextAsTask() { taskAsks += 1 }

    /// A short confirmation of what a Command did, shown over the window until it clears itself.
    private(set) var confirmation: String?

    /// Focused work is not left by accident: no switching while an Item is open.
    var canSwitchContext: Bool { !isItemOpen }

    /// Whether New Filter has a target: the Tasks list is showing and no Item covers it.
    var canCreateFilter: Bool { selected == .tasks && !isItemOpen }

    @ObservationIgnored private let defaults: UserDefaults?
    private static let lastContextKey = "lastContext"

    /// `defaults` holds the last Context; `nil` remembers nothing.
    init(remembering defaults: UserDefaults? = .standard) {
        self.defaults = defaults
        selected = defaults?.string(forKey: Self.lastContextKey).flatMap(AppContext.init(rawValue:)) ?? .tasks
    }

    /// Makes the shown Context the one a new Window (or launch) opens on: called as this Window comes to the front.
    func rememberSelected() { defaults?.set(selected.rawValue, forKey: Self.lastContextKey) }

    /// Follows a `penta://<context>[/<id>]` link: switches to the Context (closing
    /// Settings) and returns the Item ID to open there, if any. Other URLs and unknown
    /// Contexts are ignored (`nil` and nothing changes).
    func follow(_ url: URL) -> Link? {
        guard let link = Self.link(for: url) else { return nil }
        isShowingSettings = false
        selected = link.context
        return link
    }

    /// What a `penta://<context>[/<id>]` link names, without following it; nil for any other URL.
    static func link(for url: URL) -> Link? {
        guard url.scheme == "penta", let host = url.host(), let context = AppContext(rawValue: host) else { return nil }
        return Link(context: context, itemID: url.pathComponents.dropFirst().first)
    }

    /// Shows `text` for a moment and has VoiceOver say it.
    func confirm(_ text: String) {
        confirmation = text
        AccessibilityNotification.Announcement(text).post()
        confirmationTask?.cancel()
        confirmationTask = Task { [weak self] in
            guard (try? await Task.sleep(for: .seconds(2))) != nil else { return }
            self?.confirmation = nil
        }
    }

    @ObservationIgnored private var confirmationTask: Task<Void, Never>?

    /// A followed link: the Context now shown and the Item asked for.
    struct Link: Equatable {
        let context: AppContext
        let itemID: String?
    }
}

extension FocusedValues {
    /// The focused Window's state; nil while no Window is focused, which disables the commands that act on it.
    @Entry var navigation: AppNavigation?
}
