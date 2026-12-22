import CoreGraphics

/// A horizontal swipe on a Context's first screen, or from a screen edge, that switches to the neighbouring
/// Context, as the tabs are ordered: to the left for the next, to the right for the previous; none past the ends.
enum ContextSwipe {
    /// How far a drag must go, or how fast a flick, to switch.
    static let distance: CGFloat = 80
    static let speed: CGFloat = 600

    /// Whether a move at `velocity` starts a swipe: mostly horizontal, so that scrolling keeps the vertical.
    static func starts(velocity: CGSize) -> Bool {
        abs(velocity.width) > 2 * abs(velocity.height)
    }

    /// How far the shown screen moves with a finger dragged `translation` sideways where there is no
    /// neighbour: a third of the way.
    static func resisted(_ translation: CGFloat) -> CGFloat { translation / 3 }

    /// How far the switch has come, 0...1, when the finger has dragged `translation` towards the
    /// neighbour (negative: back past where it started) across a screen `width` wide.
    static func progress(translation: CGFloat, width: CGFloat) -> CGFloat {
        guard width > 0 else { return 0 }
        return min(max(translation / width, 0), 1)
    }

    /// Whether a swipe let go completes the switch rather than cancels it, given the drag `translation`
    /// and the finger's `velocity`, both towards the neighbour (negative: back): far enough, or a flick
    /// on, and never one back against the drag. Asked while dragging too, it says what letting go would do now.
    static func completes(translation: CGFloat, velocity: CGFloat) -> Bool {
        let isFar = translation >= distance && velocity >= 0
        let isFlick = velocity >= speed && translation > 0
        return isFar || isFlick
    }

    /// How the neighbouring Context comes in.
    enum Transition: Equatable {
        /// Both Contexts move side by side with the finger.
        case slide
        /// The neighbour fades in over the shown Context, which stays: no motion across the screen.
        case crossFade
    }

    /// The transition for the system's Reduce Motion setting.
    static func transition(reduceMotion: Bool) -> Transition { reduceMotion ? .crossFade : .slide }

    /// Where a touch went down.
    enum Start {
        case middle, leadingEdge, trailingEdge
    }

    /// Whether a touch that went down at `start` may begin a Context Swipe in `context`, which shows a
    /// pushed screen or not (`isPushed`), whether the touch is on a list's row (`isOnRow`) and whether a row of
    /// its list shows its swipe actions (`isRowOpen`). The caller still rules out an open Item
    /// (`canSwitchContext`) and the direction.
    /// - `middle`: first screens only, and rows only in the galleries, since elsewhere a horizontal swipe
    ///   on a row reveals its swipe actions; none while a row is open, which the list keeps to go on with the
    ///   row, close it, or close it on a touch elsewhere.
    /// - Edges: as the system's back swipe, they win over an open row.
    /// - `leadingEdge`: first screens only, rows included; on a pushed screen the back swipe wins.
    /// - `trailingEdge`: first screens, rows included, and a pushed screen that is a list (the Filter),
    ///   not an open Note or Article.
    static func starts(
        from start: Start, in context: AppContext, isPushed: Bool, isOnRow: Bool, isRowOpen: Bool = false
    ) -> Bool {
        switch start {
        case .middle: !isPushed && !isRowOpen && (!isOnRow || context == .drawings || context == .books)
        case .leadingEdge: !isPushed
        case .trailingEdge: !isPushed || context.pushesAList
        }
    }
}

extension ContextSwipe {
    /// Whether two fingers that scrolled `scrolled` (points, summed over one gesture on the Mac's trackpad)
    /// swipe between pages rather than scroll: as far as a drag that switches, and mostly across.
    static func swipes(scrolled: CGSize) -> Bool {
        abs(scrolled.width) >= distance && starts(velocity: scrolled)
    }

    /// The Context a trackpad swipe goes to on the Mac, as the system reports it (`NSEvent.deltaX` of a swipe
    /// event, or the summed `scrollingDeltaX` of a two-finger one: positive back, as WebKit goes back,
    /// negative on), or `nil` where it does nothing: past the ends, or on a pushed screen (a Filter), where
    /// the system's behaviour stays. No rows are asked about: a trackpad swipe reveals no swipe actions.
    static func target(swipeDeltaX: CGFloat, from context: AppContext, isPushed: Bool) -> AppContext? {
        guard swipeDeltaX != 0, starts(from: .middle, in: context, isPushed: isPushed, isOnRow: false) else {
            return nil
        }
        return context.neighbour(swipeDeltaX > 0 ? -1 : 1)
    }
}

extension AppContext {
    /// Whether what it pushes over its first screen is a list, not an Item: Tasks' Filter, unlike a Note
    /// or an Article, where text selection and reading go to the edge.
    var pushesAList: Bool { self == .tasks }

    /// The Context `step` tabs on, if there is one.
    func neighbour(_ step: Int) -> AppContext? {
        let all = Self.allCases
        let index = all.firstIndex(of: self)! + step
        return all.indices.contains(index) ? all[index] : nil
    }
}

#if os(iOS)
    import UIKit

    /// How far a finger has dragged sideways from where it went down. A pan's own translation counts from where
    /// the pan begins: when the app stalls meanwhile, that is where the finger already is, and the drag is lost.
    struct SidewaysDrag {
        private var touchDown: CGFloat = 0
        /// What the pan's translation leaves out.
        private var missed: CGFloat = 0

        /// Called when the pan's delegate is asked about a touch at `x`, in the view `distance` is asked in.
        mutating func touchedDown(at x: CGFloat) { touchDown = x }

        /// How far `pan` has gone, in `view`; asked at every state it reports, `began` first.
        @MainActor mutating func distance(of pan: UIPanGestureRecognizer, in view: UIView?) -> CGFloat {
            let translation = pan.translation(in: view).x
            if pan.state == .began {
                // The location of several fingers is their middle, which says nothing about where one went down.
                missed = pan.numberOfTouches > 1 ? 0 : pan.location(in: view).x - touchDown - translation
            }
            return translation + missed
        }
    }

    /// The pans on the tab bar controller's view that drive a Context Swipe, one mid-screen and one per screen
    /// edge: each starts a `ContextSlide` to the neighbour (or catches one still settling), follows the finger,
    /// and lets go at its speed. Where there is no neighbour the shown Context resists and springs back. It holds
    /// scrolling back meanwhile and leaves rows' swipe actions alone, but for a swipe from a screen edge, which
    /// wins over them.
    @MainActor final class ContextSwipeGesture: NSObject, UIGestureRecognizerDelegate {
        private enum Drag {
            /// `base`: how far the slide had come when caught, as a distance.
            case slide(ContextSlide, base: CGFloat)
            case resisting(UIView)
        }

        private unowned let tabs: ContextTabController
        private var drag: Drag?
        private var sideways = SidewaysDrag()
        /// What letting go would do at the last move, to tick when it changes.
        private var wouldComplete = false
        private let tick = UIImpactFeedbackGenerator(style: .light)

        init(tabs: ContextTabController) {
            self.tabs = tabs
            super.init()
            let pan = UIPanGestureRecognizer(target: self, action: #selector(handle))
            pan.delegate = self
            tabs.view.addGestureRecognizer(pan)
            for edge in [UIRectEdge.left, .right] {
                let edgePan = UIScreenEdgePanGestureRecognizer(target: self, action: #selector(handle))
                edgePan.edges = edge
                edgePan.delegate = self
                tabs.view.addGestureRecognizer(edgePan)
            }
        }

        /// The edge a pan starts from, whose side sets the direction: the right edge goes on (1), the left back (-1).
        private func edgeStep(_ recognizer: UIGestureRecognizer) -> Int? {
            guard let edgePan = recognizer as? UIScreenEdgePanGestureRecognizer else { return nil }
            return edgePan.edges == .right ? 1 : -1
        }

        @objc func handle(_ pan: UIPanGestureRecognizer) {
            let translation = sideways.distance(of: pan, in: tabs.view)
            let velocity = pan.velocity(in: tabs.view).x
            switch pan.state {
            case .began: begin(step: edgeStep(pan) ?? (velocity < 0 ? 1 : -1))
            case .changed: follow(translation, velocity)
            case .ended: release(translation, velocity)
            case .cancelled, .failed: release(translation, 0, cancelled: true)
            default: break
            }
        }

        private func begin(step: Int) {
            wouldComplete = false
            tick.prepare()
            if let slide = tabs.settling {
                let base = slide.grab() * slide.width
                drag = .slide(slide, base: base)
                // Caught past the threshold, it already would complete: no tick until it changes.
                wouldComplete = ContextSwipe.completes(translation: base, velocity: 0)
            } else if let slide = tabs.beginSwipe(step: step) {
                drag = .slide(slide, base: 0)
            } else if let view = tabs.selectedViewController?.view {
                drag = .resisting(view)
            }
        }

        /// How far the finger has gone towards the slide's neighbour.
        private func distance(_ translation: CGFloat, _ slide: ContextSlide, _ base: CGFloat) -> CGFloat {
            base - CGFloat(slide.step) * translation
        }

        private func follow(_ translation: CGFloat, _ velocity: CGFloat) {
            switch drag {
            case .slide(let slide, let base):
                let towards = distance(translation, slide, base)
                slide.progress = ContextSwipe.progress(translation: towards, width: slide.width)
                let completes = ContextSwipe.completes(translation: towards, velocity: -CGFloat(slide.step) * velocity)
                if completes != wouldComplete {
                    wouldComplete = completes
                    tick.impactOccurred()
                }
            case .resisting(let view):
                view.transform = CGAffineTransform(translationX: ContextSwipe.resisted(translation), y: 0)
            case nil: break
            }
        }

        private func release(_ translation: CGFloat, _ velocity: CGFloat, cancelled: Bool = false) {
            defer { drag = nil }
            switch drag {
            case .slide(let slide, let base):
                let towards = -CGFloat(slide.step) * velocity
                slide.finish(
                    completes: !cancelled
                        && ContextSwipe.completes(translation: distance(translation, slide, base), velocity: towards),
                    velocity: towards)
            case .resisting(let view):
                UIView.animate(springDuration: 0.4, bounce: 0.2) { view.transform = .identity }
            case nil: break
            }
        }

        // MARK: Rules

        func gestureRecognizer(_ recognizer: UIGestureRecognizer, shouldReceive touch: UITouch) -> Bool {
            sideways.touchedDown(at: touch.location(in: tabs.view).x)
            // No Item open; the tab bar's own touches are not swipes.
            return tabs.navigation.canSwitchContext && !(touch.view?.isDescendant(of: tabs.tabBar) ?? false)
                && ContextSwipe.starts(
                    from: start(of: recognizer), in: tabs.navigation.selected, isPushed: !tabs.showsFirstScreen,
                    isOnRow: Self.isOnRow(touch.view), isRowOpen: Self.isInListWithOpenRow(touch.view))
        }

        private func start(of recognizer: UIGestureRecognizer) -> ContextSwipe.Start {
            switch edgeStep(recognizer) {
            case 1: .trailingEdge
            case -1: .leadingEdge
            default: .middle
            }
        }

        func gestureRecognizerShouldBegin(_ recognizer: UIGestureRecognizer) -> Bool {
            guard let pan = recognizer as? UIPanGestureRecognizer else { return false }
            // An edge pan takes only a drag inward from its edge, mostly horizontal, and says so itself.
            if edgeStep(pan) != nil { return true }
            let velocity = pan.velocity(in: pan.view)
            return ContextSwipe.starts(velocity: CGSize(width: velocity.x, height: velocity.y))
        }

        /// A scroll waits for the swipe to fail, so that the screen doesn't also scroll while it slides.
        /// An edge swipe goes before every gesture of the Contexts' screens, rows' swipe actions included: it
        /// fails as soon as a touch is not at the edge, so these lose no time mid-screen. Matched by view, not
        /// type, as the swipe actions on a Filter's rows (SwiftUI's, iOS 27) are neither a pan nor on a scroll view.
        func gestureRecognizer(_ recognizer: UIGestureRecognizer, shouldBeRequiredToFailBy other: UIGestureRecognizer)
            -> Bool
        {
            if edgeStep(recognizer) != nil {
                return other.view !== tabs.view && other.view?.isDescendant(of: tabs.view) == true
            }
            return (other.view as? UIScrollView)?.panGestureRecognizer === other
        }

        /// Whether `view` is in a list's row, whose swipe actions a horizontal swipe reveals.
        private static func isOnRow(_ view: UIView?) -> Bool {
            guard let view else { return false }
            return sequence(first: view, next: \.superview).contains { $0 is UICollectionViewCell }
        }

        /// Whether `view` is in a list one of whose rows shows its swipe actions: a view as wide as the list, a
        /// few levels down (a `List`'s cell, a row of SwiftUI's swipe actions container), moved aside.
        private static func isInListWithOpenRow(_ view: UIView?) -> Bool {
            guard let view,
                let list = sequence(first: view, next: \.superview).lazy.compactMap({ $0 as? UIScrollView }).first
            else { return false }
            func isOpen(_ row: UIView, depth: Int) -> Bool {
                guard depth > 0, !row.isHidden else { return false }
                if row.bounds.width == list.bounds.width, abs(row.frame.minX) >= 1 { return true }
                return row.subviews.contains { isOpen($0, depth: depth - 1) }
            }
            return list.subviews.contains { isOpen($0, depth: 3) }
        }
    }
#endif

#if os(macOS)
    import AppKit
    import SwiftUI

    extension View {
        /// Switches Context on the trackpad's swipe between pages in this view's window, by `ContextSwipe.target`,
        /// with the plain selection change, no slide. It follows the system's "Swipe between pages": two fingers
        /// scrolling across (the default) or a three-finger swipe; with it off, neither.
        func contextTrackpadSwipe(navigation: AppNavigation, tasks: TasksWindow) -> some View {
            background(TrackpadSwipe(navigation: navigation, tasks: tasks))
        }
    }

    /// Watches its window's events from a monitor: SwiftUI's views pass no scroll on to a view behind them.
    private struct TrackpadSwipe: NSViewRepresentable {
        let navigation: AppNavigation
        let tasks: TasksWindow

        func makeCoordinator() -> Watcher { Watcher(navigation: navigation, tasks: tasks) }

        func makeNSView(context: Context) -> NSView {
            let view = NSView()
            context.coordinator.watch(view)
            return view
        }

        func updateNSView(_: NSView, context: Context) {}

        static func dismantleNSView(_: NSView, coordinator: Watcher) { coordinator.stop() }

        @MainActor final class Watcher {
            private let navigation: AppNavigation
            private let tasks: TasksWindow
            private weak var view: NSView?
            private var monitor: Any?
            /// How far two fingers have scrolled in the gesture under way; `nil` while none is followed.
            private var scrolled: CGSize?

            init(navigation: AppNavigation, tasks: TasksWindow) {
                self.navigation = navigation
                self.tasks = tasks
            }

            func watch(_ view: NSView) {
                self.view = view
                monitor = NSEvent.addLocalMonitorForEvents(matching: [.swipe, .scrollWheel]) { [weak self] event in
                    MainActor.assumeIsolated { self?.handle(event) ?? false } ? nil : event
                }
            }

            func stop() { monitor.map(NSEvent.removeMonitor) }

            /// Whether `event` switched Context, so that it goes no further. Scrolls always go on.
            private func handle(_ event: NSEvent) -> Bool {
                // Not the Settings window's events.
                guard let window = view?.window, event.window === window else { return false }
                switch event.type {
                case .swipe: return switchContext(event.deltaX)
                case .scrollWheel where NSEvent.isSwipeTrackingFromScrollEventsEnabled: follow(event)
                default: break
                }
                return false
            }

            /// Sums a two-finger scroll from touch-down to lift-off, and switches at lift-off if it swiped. The
            /// momentum after it is no swipe; nor is a scroll over a view that scrolls across, which keeps it.
            private func follow(_ scroll: NSEvent) {
                switch scroll.phase {
                case .began, .changed:
                    if scroll.phase == .began { scrolled = scrollsAcross(scroll) ? nil : .zero }
                    scrolled?.width += scroll.scrollingDeltaX
                    scrolled?.height += scroll.scrollingDeltaY
                case .ended:
                    if let scrolled, ContextSwipe.swipes(scrolled: scrolled) { _ = switchContext(scrolled.width) }
                    scrolled = nil
                default: scrolled = nil
                }
            }

            /// Whether the pointer is over a view that scrolls across (Tag suggestions), as AppKit leaves it its scroll.
            private func scrollsAcross(_ event: NSEvent) -> Bool {
                guard let hit = event.window?.contentView?.hitTest(event.locationInWindow) else { return false }
                return sequence(first: hit, next: \.superview).contains {
                    guard let scrollView = $0 as? NSScrollView else { return false }
                    return (scrollView.documentView?.frame.width ?? 0) > scrollView.contentView.bounds.width
                }
            }

            private func switchContext(_ deltaX: CGFloat) -> Bool {
                guard navigation.canSwitchContext,
                    let next = ContextSwipe.target(
                        swipeDeltaX: deltaX, from: navigation.selected,
                        isPushed: navigation.selected == .tasks && tasks.list != .filters)
                else { return false }
                navigation.selected = next
                return true
            }
        }
    }
#endif
