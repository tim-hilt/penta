# 17: `testTheMagnifierOpensTheFindBar` sometimes sees no find bar

Spec: .scratch/reliable-tests/spec.md
**ADRs:** none

**What to build:** `BookmarksUITests.swift:81` failed once in a full `make test-ui` (iPhone 15 Pro simulator): no search field within 5 s of tapping the Article's magnifier. It passed 3 of 3 times alone. Find the cause (the tap missed, or `presentFindNavigator` did nothing); don't lengthen the limit or retry.

**Blocked by:** None

**Status:** needs-triage

## Comments

The UI test is gone: `AppViewsTests.theMagnifierOpensTheFindBar` checks the button in process on the Mac, `ArticleTextViewTests` that `presentFind` opens and drives the find bar on iOS. Why the UI test sometimes saw no find bar was not found.
