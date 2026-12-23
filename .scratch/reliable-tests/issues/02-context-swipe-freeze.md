# 02: A Context Swipe always ends on a Context

Spec: .scratch/reliable-tests/spec.md
**ADRs:** ADR-0039

**What to build:** On an iPhone, a Context Swipe never freezes halfway between two Contexts, and a list is scrolled as the user left it after swiping away and back. The cause is unknown: `testAScrolledListIsStillScrolledAfterSwipingAwayAndBack` failed 2 of 21 times, and in one of them screenshots show the app stuck between Notes and Drawings for over 5 s.

Start by giving the many sample Notes distinct times. Today they tie and are ordered by random Item ID, so every launch shows another list. Then repeat the test until it fails, with the slide's steps logged and the screen captured, and fix the cause.

**Blocked by:** None (can start immediately)

**Status:** in-review

- [x] The many sample Notes are in the same order at every launch.
- [x] The cause is found and written under Comments, with the log that shows it.
- [x] A gesture harness or tab controller test reproduces the cause: red before the fix, green after.
- [x] Once the finger is up or the gesture is cancelled, the slide completes or cancels, the selected tab and `AppNavigation` agree, tabs take taps, and the setting for animations is restored.
- [x] No timeout forces a slide to its end.
- [x] The scrolled-list UI test passes 60 times in a row on the iPhone 15 Pro simulator.
- [x] `make check` and `make test-ios` pass.

## Comments

**Cause.** A finished swipe sets `AppNavigation.selected`; `ContextTabController` observes it and shows that tab one turn *later* (`show`, without animation). A swipe begun in between (a second swipe right after the first) had its tab change undone by that stale `show`: UIKit started two transitions, the slide's animator stayed paused, `settling` never cleared, tabs refused taps. Found by a harness stress test (second swipe 0 to 400 ms after the first); at 200 ms:

```
125.418 SLIDE swipeEnded completed=true to=drawings
125.435 SLIDE pan state=1
125.436 SLIDE beginSwipe step=-1 selectedIndex=2 nav=drawings
125.437 SLIDE show drawings selectedIndex=1 settling=true   <- stale, moves the tab back to 2
125.457 SLIDE startInteractive progress=0.0
125.465 SLIDE startInteractive progress=0.0                  <- a second transition; no completion ever follows
```

(Releasing the paused animator then crashed the app: "release a paused or stopped property animator".) The UI test itself did not fail in 120 runs with logging, 60 after the fix.

**Fix.** `show` does nothing while a swipe settles; a cancelled swipe shows whatever `AppNavigation.selected` is then (`swipeEnded`). Tests: `ContextTabControllerTests` (`aSelectionFromOutsideDuringASwipeShowsWhenTheSwipeIsCancelled`, red before: the swipe was cut short; `aLetGoSwipeSettles…`). The sample Notes now get distinct times (`NotesModel.addSamples`).
