# 02: Prefactor: the Context Swipe's start rule as one pure function

Spec: .scratch/context-edge-swipe/spec.md
**ADRs:** ADR-0039

**What to build:** Today's start rules (first screen only, rows only in Drawings and Books, no Item open) move out of the gesture's delegate into one pure `ContextSwipe` function that takes where the touch began (middle, leading edge, trailing edge), the Context, whether a screen is pushed, and whether the touch is on a row. Today's pan asks it with "middle". The edge cases are already decided in it per the spec's table but nothing asks them yet. No visible change.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] Unit tests (test first): every row of the spec's table, plus no edge start on an open Note or Article and the left edge never on a pushed screen
- [ ] `ContextSwipeUITests` and `ContextTabsUITests` pass unchanged
- [ ] `make check` passes
