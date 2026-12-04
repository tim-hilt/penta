# 04: From an open Filter, the right edge switches to Notes

Spec: .scratch/context-edge-swipe/spec.md
**ADRs:** ADR-0039

**What to build:** On iPhone, with a Filter open in Tasks, a swipe from the right edge switches to Notes, even on a row. The left edge, and a swipe right from anywhere off the rows, still go back to the Filters list as the system does. A swipe from the left edge in Notes brings Tasks back showing that Filter (or the Filters list when none is open). An open Note or Article gets no edge Context Swipe.

**Blocked by:** 03

**Status:** in-review

- [x] Harness cases: Filter × both edges × on/off a row; open Note and Article × right edge does nothing
- [ ] UI tests: Filter right edge → Notes, then Notes left edge → the same Filter; Filter left edge → Filters list
  - Not possible, as in 03: XCUITest's touches never begin a `UIScreenEdgePanGestureRecognizer`. The harness covers all four (a Filter's rows are not told from empty space by view, so it uses fixed heights).
- [x] A mid-row swipe left on a Filter still offers Reject (`testARowSwipedLeftOffersReject` passes)
- [x] `make check` passes
