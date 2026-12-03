# 01: Spike: interactive tab transition on the Liquid Glass tab bar

Spec: .scratch/context-swipe-transition/spec.md
**ADRs:** none

**What to build:** A throwaway prototype, outside the app's targets or on a branch, that answers whether an app-owned `UITabBarController` on iOS 26/27 iPhone still uses a custom animation controller and interaction controller from its delegate. Two placeholder tabs with `UIHostingController`s, a pan driving a `UIPercentDrivenInteractiveTransition`, both views sliding side by side while the tab bar stays still. Also checks that `bottomAccessory` and `tabBarMinimizeBehavior` keep working during and after the transition. Records the answer under `## Answer`. If the system ignores the custom transition, the effort stops here and that's reported. No fallback to hijacking SwiftUI's controller.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] Prototype runs on the iPhone simulator (iOS 26 or later)
- [ ] Answer recorded: custom transition honoured yes/no, interruptible yes/no, accessory and minimise intact yes/no, any Liquid Glass glitches seen
- [ ] A screen recording or a few frames mid-drag show both tabs side by side, with no empty area
- [ ] Prototype code not merged into the app
