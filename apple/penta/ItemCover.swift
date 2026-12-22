#if os(iOS)
    import SwiftUI
    import UIKit

    /// An open Drawing or Book over the Contexts, which a Gallery Swipe slides off with the finger,
    /// showing its Gallery underneath, as a navigation stack's back swipe does. Going to the Gallery
    /// by the item's button or VoiceOver's escape (two-finger scrub) slides it off the same way.
    /// The Contexts stay underneath, hidden and out of reach while nothing slides.
    struct ItemCover<Base: View, Item: View>: View {
        let swipe: GallerySwipe
        let isOpen: Bool
        /// Closes the item at once; called once it has slid off.
        let close: () -> Void
        @ViewBuilder let base: Base
        /// The open item, given the action that slides it off to its Gallery.
        @ViewBuilder let item: (_ goToGallery: @escaping () -> Void) -> Item

        var body: some View {
            ZStack {
                base.modifier(Underneath(swipe: swipe, isOpen: isOpen))
                if isOpen {
                    item(goToGallery)
                        .modifier(SlidingOff(swipe: swipe))
                        .accessibilityElement(children: .contain)
                        .accessibilityAction(.escape, goToGallery)
                        .background(GallerySwipeRecognizer(swipe: swipe, close: close))
                        .onPreferenceChange(GallerySwipeBlocked.self) { swipe.isBlocked = $0 }
                }
            }
            .onChange(of: isOpen) { swipe.reset() }
        }

        private func goToGallery() { swipe.slideOff(then: close) }
    }

    /// Where a Gallery Swipe has come; observed by the slide's modifiers only, so that the item and
    /// the Contexts aren't built again at every move.
    @MainActor @Observable final class GallerySwipe {
        /// How far the item has slid off, 0...1.
        fileprivate(set) var progress: CGFloat = 0
        /// Whether the Contexts show under the open item: while it slides and settles.
        fileprivate(set) var isRevealing = false
        /// Whether the item has something over it (a phone popover) that a swipe must not go past.
        fileprivate var isBlocked = false
        @ObservationIgnored fileprivate var width: CGFloat = 0
        /// Counts the drags and releases, so that a release's settling that a drag caught does nothing.
        @ObservationIgnored private var moves = 0

        fileprivate func reset() {
            progress = 0
            isRevealing = false
        }

        fileprivate func follow(_ translation: CGFloat) {
            moves += 1
            isRevealing = true
            progress = ContextSwipe.progress(translation: translation, width: width)
        }

        /// Lets go at `velocity` (points per second, rightwards): slides off and calls `close`, or back.
        fileprivate func release(completes: Bool, velocity: CGFloat, close: @escaping () -> Void) {
            moves += 1
            let move = moves
            let remaining = max(1, (completes ? 1 - progress : progress) * width)
            let spring = Animation.interpolatingSpring(
                duration: 0.35, bounce: 0, initialVelocity: (completes ? velocity : -velocity) / remaining)
            withAnimation(spring) {
                progress = completes ? 1 : 0
            } completion: { [self] in
                guard move == moves else { return }
                if completes { close() } else if progress == 0 { isRevealing = false }
            }
        }

        fileprivate func slideOff(then close: @escaping () -> Void) {
            isRevealing = true
            release(completes: true, velocity: 0, close: close)
        }
    }

    /// The Contexts under the item: hidden, out of reach and out of VoiceOver's while it covers them;
    /// while it slides, a little behind and dimmed, as under a navigation stack's back swipe.
    private struct Underneath: ViewModifier {
        let swipe: GallerySwipe
        let isOpen: Bool

        func body(content: Content) -> some View {
            let isCovered = isOpen && !swipe.isRevealing
            content
                .opacity(isCovered ? 0 : 1)
                .accessibilityHidden(isOpen)
                .allowsHitTesting(!isOpen)
                .visualEffect { [progress = isOpen ? swipe.progress : 1] effect, proxy in
                    effect.offset(x: -0.3 * proxy.size.width * (1 - progress))
                }
                .overlay { if isOpen { Color.black.opacity(0.1 * (1 - swipe.progress)).ignoresSafeArea() } }
        }
    }

    /// The item, moved right by how far it has slid off.
    private struct SlidingOff: ViewModifier {
        let swipe: GallerySwipe

        func body(content: Content) -> some View {
            content
                .onGeometryChange(for: CGFloat.self, of: \.size.width) { swipe.width = $0 }
                .visualEffect { [progress = swipe.progress] effect, proxy in
                    effect.offset(x: progress * proxy.size.width)
                }
                .shadow(color: .black.opacity(swipe.isRevealing ? 0.2 : 0), radius: 10)
        }
    }

    /// Whether something over the open item (a phone popover) holds the Gallery Swipe back.
    struct GallerySwipeBlocked: PreferenceKey {
        static let defaultValue = false
        static func reduce(value: inout Bool, nextValue: () -> Bool) { value = value || nextValue() }
    }

    /// The pan from the window's left edge that drives a Gallery Swipe: a finger's, never the Pencil's,
    /// which draws from there. It goes before every other gesture of the item (the Canvas, the
    /// Reader's scrolling), which lose no time: it fails as soon as a touch is not at the edge. Not
    /// while a sheet, popover or alert is up.
    private struct GallerySwipeRecognizer: UIViewRepresentable {
        let swipe: GallerySwipe
        let close: () -> Void

        func makeCoordinator() -> Coordinator { Coordinator(swipe: swipe) }

        func makeUIView(context: Context) -> Host {
            let host = Host()
            host.isUserInteractionEnabled = false
            host.pan = context.coordinator.pan
            context.coordinator.close = close
            return host
        }

        func updateUIView(_: Host, context: Context) { context.coordinator.close = close }

        static func dismantleUIView(_ host: Host, coordinator _: Coordinator) {
            host.pan.map { $0.view?.removeGestureRecognizer($0) }
        }

        /// Puts the pan on its window, the one view every touch of the item passes.
        final class Host: UIView {
            var pan: UIGestureRecognizer?

            override func didMoveToWindow() {
                super.didMoveToWindow()
                guard let pan else { return }
                if let window { window.addGestureRecognizer(pan) } else { pan.view?.removeGestureRecognizer(pan) }
            }
        }

        @MainActor final class Coordinator: NSObject, UIGestureRecognizerDelegate {
            let swipe: GallerySwipe
            let pan = UIScreenEdgePanGestureRecognizer()
            var close: () -> Void = {}
            /// What letting go would do at the last move, to tick when it changes.
            private var wouldComplete = false
            private var sideways = SidewaysDrag()
            private let tick = UIImpactFeedbackGenerator(style: .light)

            init(swipe: GallerySwipe) {
                self.swipe = swipe
                super.init()
                pan.edges = .left
                pan.allowedTouchTypes = [UITouch.TouchType.direct.rawValue as NSNumber]
                pan.delegate = self
                pan.addTarget(self, action: #selector(handle))
            }

            @objc private func handle(_ pan: UIScreenEdgePanGestureRecognizer) {
                let translation = sideways.distance(of: pan, in: pan.view)
                let velocity = pan.velocity(in: pan.view).x
                switch pan.state {
                case .began:
                    wouldComplete = false
                    tick.prepare()
                    swipe.follow(translation)
                case .changed:
                    swipe.follow(translation)
                    let completes = ContextSwipe.completes(translation: translation, velocity: velocity)
                    if completes != wouldComplete {
                        wouldComplete = completes
                        tick.impactOccurred()
                    }
                case .ended:
                    swipe.release(
                        completes: ContextSwipe.completes(translation: translation, velocity: velocity),
                        velocity: velocity, close: close)
                case .cancelled, .failed: swipe.release(completes: false, velocity: 0, close: close)
                default: break
                }
            }

            func gestureRecognizer(_ recognizer: UIGestureRecognizer, shouldReceive touch: UITouch) -> Bool {
                sideways.touchedDown(at: touch.location(in: recognizer.view).x)
                return !swipe.isBlocked && recognizer.view?.window?.rootViewController?.presentedViewController == nil
            }

            func gestureRecognizer(
                _: UIGestureRecognizer, shouldBeRequiredToFailBy _: UIGestureRecognizer
            ) -> Bool { true }
        }
    }
#endif
