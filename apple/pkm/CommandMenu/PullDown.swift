import SwiftUI

/// The pull down on a list scrolled to the top that opens the Command Menu: past `threshold`,
/// letting go opens it. `pull` is how far the content is dragged below its resting top (negative
/// when scrolled down the list), so a list that is not at the top never reaches the threshold.
struct PullDown {
    static let threshold: CGFloat = 80
    private(set) var isPast = false

    /// Takes the current `pull`; true when this crossed the threshold, the moment for the haptic tick.
    mutating func scrolled(by pull: CGFloat) -> Bool {
        let wasPast = isPast
        isPast = pull >= Self.threshold
        return isPast && !wasPast
    }

    /// The finger lifted: true when the menu should open. The bounce back is reported by `scrolled`.
    func released() -> Bool { isPast }
}

extension View {
    /// Pulling down on this list, a Context's first screen, past `PullDown.threshold` opens the
    /// Command Menu, with a haptic tick at the threshold. Touch only; elsewhere it does nothing.
    func pullDownOpensCommandMenu() -> some View {
        #if os(iOS)
            modifier(PullDownOpensCommandMenu())
        #else
            self
        #endif
    }
}

#if os(iOS)
    private struct PullDownOpensCommandMenu: ViewModifier {
        @Environment(AppNavigation.self) private var navigation
        @State private var pull = PullDown()
        @State private var ticks = 0

        func body(content: Content) -> some View {
            content
                // The offset is -inset at rest (a navigation bar's inset included).
                .onScrollGeometryChange(for: CGFloat.self) {
                    -($0.contentOffset.y + $0.contentInsets.top)
                } action: { _, distance in
                    if pull.scrolled(by: distance) { ticks += 1 }
                }
                .onScrollPhaseChange { old, new in
                    if old == .interacting && new != .interacting && pull.released() {
                        navigation.isShowingCommandMenu = true
                    }
                }
                .sensoryFeedback(.impact, trigger: ticks)
        }
    }
#endif
