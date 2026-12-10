# Flaky: ContextSwipeUITests.testSwipingFromTheLeftEdgeOnAFilterGoesBackToTheFiltersList

Status: needs-triage

Failed in a full `make test-ui` on iPhone 15 Pro (`ContextTabsUITests.swift:224`: "back on the Filters list"), then passed and failed in two lone runs, and passed once without the change under test (a Bookmarks-only fix).
Run: `make test-ui ONLY=pentaUITests/ContextSwipeUITests/testSwipingFromTheLeftEdgeOnAFilterGoesBackToTheFiltersList`.
