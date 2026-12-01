import Foundation

/// The Items opened last, newest first, kept per Device in its defaults like the chosen Theme.
/// What the Command Menu lists for an empty field; Items that are gone are left out by the core.
struct RecentItems {
    /// Where the list is kept.
    private static let key = "recentItems"
    /// How many Items are kept: a list to glance at, not to scroll.
    static let limit = 8

    var defaults: UserDefaults = .look

    /// The Items, newest first; none if nothing is stored.
    var items: [CommandRecent] {
        (defaults.stringArray(forKey: Self.key) ?? []).compactMap { entry in
            let parts = entry.split(separator: "/", maxSplits: 1).map(String.init)
            guard parts.count == 2, let context = AppContext(rawValue: parts[0]) else { return nil }
            return CommandRecent(context: context.commandContext, id: parts[1])
        }
    }

    /// Puts the Item `id` of `context` first, once, and forgets the oldest beyond the limit.
    func record(_ context: AppContext, id: String) {
        let entry = "\(context.rawValue)/\(id)"
        let others = (defaults.stringArray(forKey: Self.key) ?? []).filter { $0 != entry }
        defaults.set(Array(([entry] + others).prefix(Self.limit)), forKey: Self.key)
    }
}
