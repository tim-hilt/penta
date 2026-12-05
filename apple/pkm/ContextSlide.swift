#if os(iOS)
    import UIKit

    /// One Context Swipe's transition in the tab bar controller: the destination's view sits beside the
    /// shown one in the transition's container and both move by its width, the tab bar staying still;
    /// with `.crossFade` the destination instead fades in over the shown one, nothing moving sideways.
    /// The finger sets `progress`; `finish` lets go at the finger's speed and the transition settles with
    /// a spring. A settling slide can be caught again with `grab`.
    @MainActor
    final class ContextSlide: NSObject, UIViewControllerAnimatedTransitioning,
        UIViewControllerInteractiveTransitioning
    {
        /// 1 to the next Context, -1 to the previous.
        let step: Int
        let transition: ContextSwipe.Transition
        /// The container's width once the transition has started; 0 before.
        private(set) var width: CGFloat = 0
        /// How far the slide has come, 0...1. May be set before UIKit starts the transition.
        var progress: CGFloat = 0 { didSet { animator?.fractionComplete = progress } }
        /// How many Contexts the swipe goes on once it completes: the slide shows only the first.
        private(set) var contexts = 1
        /// Whether UIKit has started the transition.
        var isStarted: Bool { animator != nil }

        private let onEnd: (_ completed: Bool) -> Void
        private var context: UIViewControllerContextTransitioning?
        private var animator: UIViewPropertyAnimator?
        private var letGo: (completes: Bool, velocity: CGFloat)?

        /// `onEnd` is told whether the switch completed or was cancelled, once the views have settled.
        init(step: Int, transition: ContextSwipe.Transition, onEnd: @escaping (Bool) -> Void) {
            self.step = step
            self.transition = transition
            self.onEnd = onEnd
        }

        /// Stops a settling slide under the finger; returns how far it had come, 0...1.
        func grab() -> CGFloat {
            letGo = nil
            guard let animator else { return progress }
            animator.pauseAnimation()
            animator.isReversed = false
            progress = animator.fractionComplete
            return progress
        }

        /// Lets go at `velocity` (points per second, towards the neighbour): completes or cancels,
        /// springing from that speed. `contexts` is how many Contexts a completed swipe goes on.
        func finish(completes: Bool, velocity: CGFloat, contexts: Int) {
            self.contexts = contexts
            guard let animator else {
                letGo = (completes, velocity)  // UIKit starts the transition a turn after the request.
                return
            }
            let remaining = max(1, (completes ? 1 - animator.fractionComplete : animator.fractionComplete) * width)
            let relative = (completes ? velocity : -velocity) / remaining
            animator.isReversed = !completes
            animator.continueAnimation(
                withTimingParameters: UISpringTimingParameters(
                    dampingRatio: 0.9, initialVelocity: CGVector(dx: relative, dy: 0)),
                durationFactor: 0)
        }

        // MARK: UIKit

        func transitionDuration(using _: UIViewControllerContextTransitioning?) -> TimeInterval { 0.4 }

        /// Not used while interactive; plays the slide through.
        func animateTransition(using context: UIViewControllerContextTransitioning) {
            makeAnimator(context)?.startAnimation()
        }

        func startInteractiveTransition(_ context: UIViewControllerContextTransitioning) {
            self.context = context
            guard let animator = makeAnimator(context) else { return }
            self.animator = animator
            animator.pauseAnimation()
            animator.fractionComplete = progress
            if let letGo { finish(completes: letGo.completes, velocity: letGo.velocity, contexts: contexts) }
        }

        private func makeAnimator(_ context: UIViewControllerContextTransitioning) -> UIViewPropertyAnimator? {
            guard let from = context.view(forKey: .from), let to = context.view(forKey: .to),
                let toController = context.viewController(forKey: .to)
            else {
                context.completeTransition(false)
                onEnd(false)
                return nil
            }
            let container = context.containerView
            width = container.bounds.width
            let side = CGFloat(step) * width
            container.addSubview(to)
            to.frame = context.finalFrame(for: toController)
            switch transition {
            case .slide: to.transform = CGAffineTransform(translationX: side, y: 0)
            case .crossFade: to.alpha = 0
            }
            let animator = UIViewPropertyAnimator(duration: transitionDuration(using: context), curve: .linear) {
                switch self.transition {
                case .slide:
                    from.transform = CGAffineTransform(translationX: -side, y: 0)
                    to.transform = .identity
                case .crossFade: to.alpha = 1
                }
            }
            animator.addCompletion { [weak self] position in
                let completed = position == .end
                from.transform = .identity
                to.transform = .identity
                to.alpha = 1
                if context.isInteractive {
                    if completed {
                        context.finishInteractiveTransition()
                    } else {
                        context.cancelInteractiveTransition()
                    }
                }
                context.completeTransition(completed)
                self?.onEnd(completed)
            }
            return animator
        }
    }
#endif
