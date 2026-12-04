# 03: Context Swipe from the screen edges on first screens, over rows

Spec: .scratch/context-edge-swipe/spec.md
**ADRs:** ADR-0039

**What to build:** On iPhone, a swipe from the left or right screen edge on a Context's first screen switches to the neighbouring Context, even when it starts on a row: Filters list → Notes, Notes ↔ Tasks and Drawings, Bookmarks ↔ Drawings and Books. Past Tasks or Books it resists. The edge sets the direction; a swipe away from the edge's direction does nothing. It slides, springs, is catchable and cross-fades under Reduce Motion exactly as today's Context Swipe. A swipe started mid-row still reveals the row's actions, and a full mid-row swipe still runs them. Uses the start rule (02) and the arbitration found in 01. Updates the **Context Swipe** glossary entry as the spec words it.

**Blocked by:** 01, 02

**Status:** in-review

- [x] Harness cases: every first screen × both edges × on/off a row, as the spec's table
- [ ] UI tests (edge starts a few points in, absolute points): Notes right edge on a row → Drawings; Notes left edge on a row → Tasks; Bookmarks left edge on a row → Drawings
  - Not possible: XCUITest's touches (1–10 pt in, also at 0) never begin a `UIScreenEdgePanGestureRecognizer` (checked by logging), so on a row the row's swipe wins and off a row the middle pan switches. The harness covers these cases with edge-flagged touches.
- [x] `testSwipingOnARowShowsItsActions` and the other `ContextSwipeUITests` pass unchanged
- [x] An edge swipe that turns vertical scrolls instead (harness)
- [x] Glossary entry updated
- [x] `make check` passes

The harness's edge-pan canary test is gone: the app's own edge pans sit on the same touches, and the table cases fail without the edge flag.
