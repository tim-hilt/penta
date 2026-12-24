# 18: `testAFullSwipeDeletesABookmarkAfterAsking` is flaky

Status: needs-triage

`BookmarksUITests/testAFullSwipeDeletesABookmarkAfterAsking` sometimes fails at "the dialog asks" (iPhone 15 Pro simulator): the full swipe brings up no confirmation. Seen failing on `815de086` without local changes, and passing on a rerun.
