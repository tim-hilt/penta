# 02: A Context Swipe always ends on a Context

Spec: .scratch/reliable-tests/spec.md
**ADRs:** ADR-0039

**What to build:** On an iPhone, a Context Swipe never freezes halfway between two Contexts, and a list is scrolled as the user left it after swiping away and back. The cause is unknown: `testAScrolledListIsStillScrolledAfterSwipingAwayAndBack` failed 2 of 21 times, and in one of them screenshots show the app stuck between Notes and Drawings for over 5 s.

Start by giving the many sample Notes distinct times. Today they tie and are ordered by random Item ID, so every launch shows another list. Then repeat the test until it fails, with the slide's steps logged and the screen captured, and fix the cause.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] The many sample Notes are in the same order at every launch.
- [ ] The cause is found and written under Comments, with the log that shows it.
- [ ] A gesture harness or tab controller test reproduces the cause: red before the fix, green after.
- [ ] Once the finger is up or the gesture is cancelled, the slide completes or cancels, the selected tab and `AppNavigation` agree, tabs take taps, and the setting for animations is restored.
- [ ] No timeout forces a slide to its end.
- [ ] The scrolled-list UI test passes 60 times in a row on the iPhone 15 Pro simulator.
- [ ] `make check` and `make test-ios` pass.
