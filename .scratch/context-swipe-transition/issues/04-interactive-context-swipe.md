# 04: Context Swipe slides the neighbouring Context in with the finger

Spec: .scratch/context-swipe-transition/spec.md
**ADRs:** ADR from 03 (iPhone tabs are an app-owned UITabBarController)

**What to build:** On iPhone, a Context Swipe drives the tab bar controller's interactive transition:
- While the finger moves, the current Context and its neighbour sit side by side, both live and as they were left, moving with the finger. The tab bar stays still and there's never an empty area.
- On release, a far drag or a flick completes, and a short slow drag or a flick back cancels. The finish or cancel springs from the finger's speed, and the user can catch it with a new swipe.
- The user can reverse mid-swipe. Two swipes in a row go two Contexts on.
- Past Tasks or Books the content resists (one third) and springs back.
- The selection, the tab item, the "+" and the haptic change only when the switch completes.
- Gesture rules are unchanged: first screen only, no Item open, row swipe actions keep their rows except in Drawings and Books, scrolling held back, the edge back-swipe wins on pushed screens.

`ContextSwipe` gains the progress and complete/cancel decisions. `ContextPager`, the offset modifier and the two-phase out/in slide are removed.

**Blocked by:** 03

**Status:** done

- [x] `ContextSwipeTests` (test first): progress from translation and width, clamped and safe at zero width; complete or cancel for far drag, short flick, flick back and reversal; resistance at the ends
- [x] Unit test: a completed transition sets `AppNavigation.selected`, a cancelled one doesn't
- [x] `ContextSwipeUITests` pass unchanged; new UI tests: a short slow drag stays; two swipes go two Contexts on; the "+" identifier matches the Context in front after a swipe; a scrolled list is still scrolled after swiping away and back
  - New tests are in `ContextTabsUITests.swift`.
- [x] Checked by eye on a simulator recording: both Contexts visible mid-swipe, no black or white area, in light and Dark mode
  - The tab item and "+" change about 0.15 s after the slide looks settled: the spring's tail.
- [ ] No dropped frames during a drag on the iPhone 15 Pro (Instruments hitches, release build)
  - Open: not measured; needs the device.
- [x] `make check` passes
