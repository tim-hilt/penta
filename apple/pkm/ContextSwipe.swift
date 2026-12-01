import SwiftUI

/// A horizontal swipe on a Context's first screen that switches to the neighbouring Context, as the
/// tabs are ordered: to the left for the next, to the right for the previous; none past the ends.
enum ContextSwipe {
    /// How far a drag must go, or how fast a flick, to switch.
    static let distance: CGFloat = 80
    static let speed: CGFloat = 600

    /// Whether a move at `velocity` starts a swipe: mostly horizontal, so that scrolling keeps the vertical.
    static func starts(velocity: CGSize) -> Bool {
        abs(velocity.width) > 2 * abs(velocity.height)
    }

    /// The step through the Contexts of a swipe let go at `translation` and `velocity`, if it switches:
    /// 1 to the next, -1 to the previous.
    static func step(translation: CGSize, velocity: CGSize) -> Int? {
        guard abs(translation.width) > abs(translation.height) else { return nil }
        let isFar = abs(translation.width) >= distance && velocity.width * translation.width >= 0
        let isFlick = abs(velocity.width) >= speed && velocity.width * translation.width > 0
        guard isFar || isFlick else { return nil }
        return translation.width < 0 ? 1 : -1
    }
}

extension AppContext {
    /// The Context `step` tabs on, if there is one.
    func neighbour(_ step: Int) -> AppContext? {
        let all = Self.allCases
        let index = all.firstIndex(of: self)! + step
        return all.indices.contains(index) ? all[index] : nil
    }
}

extension View {
    /// Swiping left or right on this view, a Context's first screen, switches Contexts (iPhone only).
    /// A swipe that starts on a list's row is the row's own unless `onRows`.
    func swipeSwitchesContext(onRows: Bool = false) -> some View {
        #if os(iOS)
            modifier(SwipeSwitchesContext(onRows: onRows))
        #else
            self
        #endif
    }
}

#if os(iOS)
    private struct SwipeSwitchesContext: ViewModifier {
        let onRows: Bool
        @Environment(AppNavigation.self) private var navigation
        @Environment(\.horizontalSizeClass) private var sizeClass
        @State private var switches = 0

        func body(content: Content) -> some View {
            content
                .gesture(
                    SwipeRecognizer(isEnabled: sizeClass == .compact, onRows: onRows) { step in
                        guard navigation.canSwitchContext, let next = navigation.selected.neighbour(step) else {
                            return
                        }
                        navigation.selected = next
                        switches += 1
                    }
                )
                .sensoryFeedback(.selection, trigger: switches)
        }
    }

    /// A pan that takes only horizontal moves, beside the scrolling, and leaves rows' swipe actions alone.
    private struct SwipeRecognizer: UIGestureRecognizerRepresentable {
        let isEnabled: Bool
        let onRows: Bool
        let onSwipe: (Int) -> Void

        func makeCoordinator(converter: CoordinateSpaceConverter) -> Coordinator { Coordinator() }

        func makeUIGestureRecognizer(context: Context) -> UIPanGestureRecognizer {
            let pan = UIPanGestureRecognizer()
            pan.delegate = context.coordinator
            return pan
        }

        func updateUIGestureRecognizer(_ pan: UIPanGestureRecognizer, context: Context) {
            pan.isEnabled = isEnabled
            context.coordinator.onRows = onRows
        }

        func handleUIGestureRecognizerAction(_ pan: UIPanGestureRecognizer, context: Context) {
            guard pan.state == .ended else { return }
            let translation = pan.translation(in: pan.view)
            let velocity = pan.velocity(in: pan.view)
            if let step = ContextSwipe.step(
                translation: CGSize(width: translation.x, height: translation.y),
                velocity: CGSize(width: velocity.x, height: velocity.y))
            {
                onSwipe(step)
            }
        }

        final class Coordinator: NSObject, UIGestureRecognizerDelegate {
            var onRows = false

            func gestureRecognizer(_: UIGestureRecognizer, shouldReceive touch: UITouch) -> Bool {
                onRows || !Self.isOnRow(touch.view)
            }

            func gestureRecognizerShouldBegin(_ recognizer: UIGestureRecognizer) -> Bool {
                guard let pan = recognizer as? UIPanGestureRecognizer else { return false }
                let velocity = pan.velocity(in: pan.view)
                return ContextSwipe.starts(velocity: CGSize(width: velocity.x, height: velocity.y))
            }

            func gestureRecognizer(
                _: UIGestureRecognizer, shouldRecognizeSimultaneouslyWith _: UIGestureRecognizer
            ) -> Bool { true }

            /// Whether `view` is in a list's row, whose swipe actions a horizontal swipe reveals.
            private static func isOnRow(_ view: UIView?) -> Bool {
                guard let view else { return false }
                return sequence(first: view, next: \.superview).contains { $0 is UICollectionViewCell }
            }
        }
    }
#endif
