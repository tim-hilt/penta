# Two UI tests fail now and then in the full run

Status: needs-triage

Both failed once in a full `make test-ui` (iPhone 15 Pro simulator, iOS 27, 2026-12-22) and passed 4 of 4 times run on their own, 2 of them on b3b2df27:

- `ContextSwipeUITests/testSwipingFromTheLeftEdgeOnABookmarkSwitchesToDrawings`: "back to Drawings", `new-drawing` doesn't show within 5 s.
- `ManageTagsUITests/testChangeColorOpensThePicker`: the `backlog` navigation bar doesn't show within 5 s.

Cause unknown. The machine was under heavy load at the start of that run.
