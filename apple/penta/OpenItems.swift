import SwiftUI

/// Which Window has which Item open (ADR-0046), app-wide. An Item is open in at most one Window. Each Window
/// registers how to tell whether it has an Item open, asked when needed, so that closing an Item frees it
/// without being told.
@MainActor
final class OpenItems {
    static let shared = OpenItems()
    /// An Item, by its Context and ID.
    struct Item: Hashable {
        let context: AppContext
        let id: String
    }

    private struct Seat {
        let holds: (Item) -> Bool
        let bringToFront: () -> Void
        let receive: (AppLinks.Incoming) -> Void
    }

    private var seats: [ObjectIdentifier: Seat] = [:]
    /// The Window in front: the key one on a Mac, the foreground-active one on an iPad.
    private var front: ObjectIdentifier?

    /// Makes `window` known, with how to tell whether it has an Item open, bring it to the front and have it handle
    /// what arrives from outside.
    func register(
        _ window: AnyObject, holds: @escaping (Item) -> Bool, bringToFront: @escaping () -> Void,
        receive: @escaping (AppLinks.Incoming) -> Void
    ) {
        seats[ObjectIdentifier(window)] = Seat(holds: holds, bringToFront: bringToFront, receive: receive)
    }

    /// `window` closed: its Item is free, and it is no longer in front.
    func unregister(_ window: AnyObject) {
        let id = ObjectIdentifier(window)
        seats[id] = nil
        if front == id { front = nil }
    }

    /// `window` came to the front.
    func becameFront(_ window: AnyObject) { front = ObjectIdentifier(window) }

    /// Hands `incoming` to the Window in front if that isn't `window`. False if `window` is to handle it itself.
    func hand(_ incoming: AppLinks.Incoming, from window: AnyObject) -> Bool {
        guard let front, front != ObjectIdentifier(window), let seat = seats[front] else { return false }
        seat.receive(incoming)
        return true
    }

    /// Brings the Window other than `window` that has `item` open to the front. False if there is none.
    func bringToFront(_ item: Item, besides window: AnyObject) -> Bool {
        let own = ObjectIdentifier(window)
        guard let holder = seats.first(where: { $0.key != own && $0.value.holds(item) }) else { return false }
        holder.value.bringToFront()
        return true
    }
}

extension EnvironmentValues {
    /// The app's one record, set at the scenes.
    @Entry var openItems = MainActor.assumeIsolated { OpenItems.shared }
}

extension EnvironmentValues {
    /// The Window's way of opening Items; nil outside a Window.
    @Entry var links: AppLinks?
}
