# Flaky: BookmarksUITests.testSwipingLeftThenDeleteDeletesABookmarkAfterAsking

Status: needs-triage

Fails 4 of 5 lone runs on iPhone 15 Pro (after f9d3fb2, which added the check), `BookmarksUITests.swift:67`:
"the dialog points at the row (0.0, 373.7, 393.0, 86.3), not (10.0, 182.3, 240.0, 80.0)". The row's frame
differs between runs (y 199, 201, 373), so the row may be read mid-animation, or the dialog points at another row.
Run: `make test-ui ONLY=pentaUITests/BookmarksUITests/testSwipingLeftThenDeleteDeletesABookmarkAfterAsking`.
