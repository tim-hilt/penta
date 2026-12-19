import SwiftUI

/// Which Window has which Item open (ADR-0046), app-wide. An Item is open in at most one Window. Each Window
/// registers what it has open, asked when needed, so that closing an Item frees it without being told.
@MainActor
final class OpenItems {
    /// An Item, by its Context and ID.
    struct Item: Hashable {
        let context: AppContext
        let id: String
    }

    private struct Seat {
        let current: () -> Item?
        let bringToFront: () -> Void
    }

    private var seats: [ObjectIdentifier: Seat] = [:]

    /// Makes `window` known, with how to read its open Item and bring it to the front.
    func register(_ window: AnyObject, current: @escaping () -> Item?, bringToFront: @escaping () -> Void) {
        seats[ObjectIdentifier(window)] = Seat(current: current, bringToFront: bringToFront)
    }

    /// `window` closed: its Item is free.
    func unregister(_ window: AnyObject) { seats[ObjectIdentifier(window)] = nil }

    /// Brings the Window other than `window` that has `item` open to the front. False if there is none.
    func bringToFront(_ item: Item, besides window: AnyObject) -> Bool {
        let own = ObjectIdentifier(window)
        guard let holder = seats.first(where: { $0.key != own && $0.value.current() == item }) else { return false }
        holder.value.bringToFront()
        return true
    }
}

extension EnvironmentValues {
    /// The app's one record, set at the scenes.
    @Entry var openItems = MainActor.assumeIsolated { OpenItems() }
}

extension EnvironmentValues {
    /// The Window's way of opening Items; nil outside a Window.
    @Entry var links: AppLinks?
}
