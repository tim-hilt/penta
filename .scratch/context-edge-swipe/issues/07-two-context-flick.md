# 07: A strong flick goes two Contexts on

Spec: .scratch/context-edge-swipe/spec.md
**ADRs:** ADR-0039

**What to build:** On iPhone, a Context Swipe released with a strong flick switches two Contexts on, clamped at Tasks and Books, e.g. Notes → Bookmarks. It completes the slide to the neighbour and then switches the next at once, without a second interactive transition (back-to-back transitions blank the screen, per the `context-swipe-transition` spike). `AppNavigation.selected`, the tab item, the "+" and the haptic land on the final Context once.

**Blocked by:** 02

<<<<<<< HEAD
**Status:** wontfix (a swipe never skips a Context)
=======
**Status:** wontfix (a swipe never skips a Context)
>>>>>>> parent of 717baad (Implement .scratch/context-edge-swipe/issues/07-two-context-flick.md)

- [ ] Unit tests (test first): how many Contexts a release goes on, from velocity, clamped at the ends
- [ ] Unit test: a two-step switch sets the selection once, to the Context two on
- [ ] Harness case: a strong flick in Notes ends on Bookmarks with no blank frame
- [ ] `make check` passes
