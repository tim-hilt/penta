# 01: Spike: interactive tab transition on the Liquid Glass tab bar

Spec: .scratch/context-swipe-transition/spec.md
**ADRs:** none

**What to build:** A throwaway prototype, outside the app's targets or on a branch, that answers whether an app-owned `UITabBarController` on iOS 26/27 iPhone still uses a custom animation controller and interaction controller from its delegate. Two placeholder tabs with `UIHostingController`s, a pan driving a `UIPercentDrivenInteractiveTransition`, both views sliding side by side while the tab bar stays still. Also checks that `bottomAccessory` and `tabBarMinimizeBehavior` keep working during and after the transition. Records the answer under `## Answer`. If the system ignores the custom transition, the effort stops here and that's reported. No fallback to hijacking SwiftUI's controller.

**Blocked by:** None (can start immediately)

**Status:** in-review

- [x] Prototype runs on the iPhone simulator (iOS 26 or later)
- [x] Answer recorded: custom transition honoured yes/no, interruptible yes/no, accessory and minimise intact yes/no, any Liquid Glass glitches seen
- [x] A screen recording or a few frames mid-drag show both tabs side by side, with no empty area
- [x] Prototype code not merged into the app

## Answer

Prototype: `spike/` (`./run.sh hold|finish|cancel|interrupt|minimise`; not part of any target). iPhone 15 Pro simulator, iOS 27.0, Xcode 27.2. A pan-less autodrive sets `selectedIndex` and drives `UIPercentDrivenInteractiveTransition` by `update(0.5)`/`finish()`/`cancel()`, which is what a pan would do.

- **Custom transition honoured: yes.** The delegate's `animationControllerForTransitionFrom:to:` and `interactionControllerFor:` are both called; `animateTransition` runs with `isInteractive == true`. Frames: `spike/frames/minimise-mid.png` (both Contexts side by side, Tasks left, Notes right, no empty area, tab bar still). `after-cancel.png`: cancel springs back, `selectedIndex` returns to 0; `finish` ends on Notes with the selection pill moved.
- **Interruptible: no (naive).** Requesting a second transition (`selectedIndex = 0`) while the first is settling gives a blank content area and "Unbalanced calls to begin/end appearance transitions" (`frames/interrupt-blank.png`). Only tested with one reused `UIPercentDrivenInteractiveTransition`. Not tried: `interruptibleAnimator(using:)` with `UIViewPropertyAnimator`, the likelier route for catching a settling swipe (story 12). Issue 04 must check this, or block new swipes until settled.
- **Accessory and minimise intact: accessory yes, minimise unverified.** `bottomAccessory` stays visible and still through the transition and after finish/cancel; its glass tints with the content behind it. `tabBarMinimizeBehavior = .onScrollDown` was set, but a programmatic `setContentOffset` doesn't trigger minimising (needs a real touch scroll), so it couldn't be checked here. Verify by hand or in issue 03.
- **Liquid Glass glitches:** the selection pill stays on the old tab during the drag and moves on finish (fine). Mid-drag the tab bar glass shows the blurred refraction of content behind it, as expected. None else seen.
- **Notes for later:** a transition requested in the same run-loop turn as `selectedIndex = n` starts only on the next turn, so `update(_:)` calls before `startInteractiveTransition` are lost; a pan's `.began` then `.changed` is fine.

Verdict: UIKit honours the custom interactive transition on the Liquid Glass tab bar. The effort continues.
