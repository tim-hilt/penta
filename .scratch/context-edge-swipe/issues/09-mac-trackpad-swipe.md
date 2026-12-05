# 09: Two-finger trackpad swipe switches Context on the Mac

Spec: .scratch/context-edge-swipe/spec.md
**ADRs:** ADR-0039

**What to build:** On the Mac, a two-finger trackpad swipe left or right on a Context's first screen switches to the neighbouring Context, with the existing selection change (no slide), only when the system's "Swipe between pages" setting allows it. On a Filter the system's behaviour stays. Direction and ends follow `ContextSwipe`.

**Blocked by:** 02

**Status:** in-review

- [x] Unit test: the swipe's direction maps to the neighbour, none past the ends
- [ ] Checked by hand with the system setting on and off
- [ ] Existing Mac UI tests pass unchanged
- [x] `make check` passes

Review: `.swipe` events come only with the three-finger setting; the default two-finger one is followed from phased scroll events while `NSEvent.isSwipeTrackingFromScrollEventsEnabled`. Check both settings by hand. There are no Mac UI tests in `make test-ui`.
