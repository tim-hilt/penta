# Flaky: GestureHarnessTests.aSwipeMidScreenOffTheRowsSwitchesContext

Status: needs-triage

Failed in 2 of 3 full `make test-ios` runs on the iPhone 15 Pro simulator (GestureHarnessTests.swift:13: the context stayed Notes), while the Books Scrubber was in progress; it passes alone and passed in a full run without those changes. Nothing in them touches context swipes, so it's likely load- or order-dependent.

## Comments

- Not reproduced since: passed in 4 full `make test-ios` runs, 3 runs of every suite up to it, and 3 runs of the suite under CPU load. Keyboards from earlier tests are ruled out, as a swipe still works with one up. A likely cause is gone: finished tests left their windows, web views among them, on screen (now `TestWindows`), which nearly doubled the full run (650 s, now 380 s). Close it if it doesn't come back.
