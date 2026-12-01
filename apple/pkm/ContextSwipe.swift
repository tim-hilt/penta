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

    /// How far the shown screen moves with a finger dragged `translation` sideways: with it towards a
    /// neighbour, a third of the way where there is none.
    static func offset(following translation: CGFloat, hasNeighbour: Bool) -> CGFloat {
        hasNeighbour ? translation : translation / 3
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
    /// How far the shown Context is moved sideways by a swipe; its tab's stack moves by it, the tab bar stays.
    @MainActor @Observable final class ContextPager {
        var offset: CGFloat = 0
    }

    extension View {
        /// Moves this tab's content sideways with a swipe between Contexts.
        func paged(by pager: ContextPager) -> some View {
            offset(x: pager.offset)
        }
    }

    private struct SwipeSwitchesContext: ViewModifier {
        let onRows: Bool
        @Environment(AppNavigation.self) private var navigation
        @Environment(ContextPager.self) private var pager
        @Environment(\.horizontalSizeClass) private var sizeClass
        @State private var switches = 0

        func body(content: Content) -> some View {
            content
                .gesture(SwipeRecognizer(isEnabled: sizeClass == .compact, onRows: onRows, onChange: follow))
                .sensoryFeedback(.selection, trigger: switches)
        }

        /// The Context a swipe of `translation` leads to, if any.
        private func neighbour(towards translation: CGFloat) -> AppContext? {
            guard navigation.canSwitchContext, translation != 0 else { return nil }
            return navigation.selected.neighbour(translation < 0 ? 1 : -1)
        }

        private func follow(_ swipe: SwipeRecognizer.Swipe) {
            switch swipe {
            case .moved(let translation):
                pager.offset = ContextSwipe.offset(
                    following: translation, hasNeighbour: neighbour(towards: translation) != nil)
            case .ended(let translation, let velocity, let width):
                guard let step = ContextSwipe.step(translation: translation, velocity: velocity),
                    let next = neighbour(towards: -CGFloat(step))
                else {
                    withAnimation(.snappy) { pager.offset = 0 }
                    return
                }
                turn(to: next, step: CGFloat(step), width: width)
            case .cancelled:
                withAnimation(.snappy) { pager.offset = 0 }
            }
        }

        /// Slides the screen out on the side swiped to, then the next one in from the other side.
        private func turn(to next: AppContext, step: CGFloat, width: CGFloat) {
            let out = 0.12
            withAnimation(.easeIn(duration: out)) { pager.offset = -step * width }
            switches += 1
            // Not an animation's completion: SwiftUI leaves some uncalled.
            Task { [pager, navigation] in
                try? await Task.sleep(for: .seconds(out))
                navigation.selected = next
                pager.offset = step * width
                // After the next tab is shown at the side, so that it slides in from there.
                await Task.yield()
                withAnimation(.snappy(duration: 0.25)) { pager.offset = 0 }
            }
        }
    }

    /// A pan that takes only horizontal moves, holding the scrolling back meanwhile, and leaves rows'
    /// swipe actions alone.
    private struct SwipeRecognizer: UIGestureRecognizerRepresentable {
        enum Swipe {
            case moved(CGFloat)
            case ended(translation: CGSize, velocity: CGSize, width: CGFloat)
            case cancelled
        }

        let isEnabled: Bool
        let onRows: Bool
        let onChange: (Swipe) -> Void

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
            let window = pan.view?.window
            let translation = pan.translation(in: window)
            switch pan.state {
            case .began, .changed:
                onChange(.moved(translation.x))
            case .ended:
                let velocity = pan.velocity(in: window)
                onChange(
                    .ended(
                        translation: CGSize(width: translation.x, height: translation.y),
                        velocity: CGSize(width: velocity.x, height: velocity.y),
                        width: window?.bounds.width ?? 400))
            case .cancelled, .failed:
                onChange(.cancelled)
            default:
                break
            }
        }

        final class Coordinator: NSObject, UIGestureRecognizerDelegate {
            var onRows = false
            /// Whether the touch went down on a list's row.
            private var isOnRow = false

            func gestureRecognizer(_: UIGestureRecognizer, shouldReceive touch: UITouch) -> Bool {
                isOnRow = Self.isOnRow(touch.view)
                return true
            }

            func gestureRecognizerShouldBegin(_ recognizer: UIGestureRecognizer) -> Bool {
                guard let pan = recognizer as? UIPanGestureRecognizer, onRows || !isOnRow else { return false }
                let velocity = pan.velocity(in: pan.view)
                return ContextSwipe.starts(velocity: CGSize(width: velocity.x, height: velocity.y))
            }

            /// A scroll waits for the swipe to fail, so that the screen doesn't also scroll while it slides.
            func gestureRecognizer(
                _: UIGestureRecognizer, shouldBeRequiredToFailBy other: UIGestureRecognizer
            ) -> Bool {
                (other.view as? UIScrollView)?.panGestureRecognizer === other
            }

            /// Whether `view` is in a list's row, whose swipe actions a horizontal swipe reveals.
            private static func isOnRow(_ view: UIView?) -> Bool {
                guard let view else { return false }
                return sequence(first: view, next: \.superview).contains { $0 is UICollectionViewCell }
            }
        }
    }
#endif
