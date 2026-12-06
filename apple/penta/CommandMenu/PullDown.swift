import SwiftUI

/// The pull down on a list scrolled to the top that opens the Command Menu: a drag that began with
/// the list at its top and pulled it past `threshold` opens it on letting go. A drag that began
/// further down the list only scrolls, even when it carries on past the top.
struct PullDown {
    static let threshold: CGFloat = 80
    /// How far the content is dragged below its resting top; negative when scrolled down the list.
    private var pull: CGFloat = 0
    /// The finger touched down with the list at its top: only then does pulling count.
    private var isAtTopTouch = false
    private(set) var isPast = false

    /// The finger touched down.
    mutating func touched() {
        // Half a point of slack for a top that rests on a fraction of a point.
        isAtTopTouch = pull > -0.5
    }

    /// Takes the current `pull`; true when this crossed the threshold, the moment for the haptic tick.
    mutating func scrolled(by pull: CGFloat) -> Bool {
        self.pull = pull
        let wasPast = isPast
        isPast = isAtTopTouch && pull >= Self.threshold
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
                    if new == .interacting && old != .interacting { pull.touched() }
                    if old == .interacting && new != .interacting && pull.released() {
                        navigation.isShowingCommandMenu = true
                    }
                }
                .sensoryFeedback(.impact, trigger: ticks)
        }
    }
#endif
