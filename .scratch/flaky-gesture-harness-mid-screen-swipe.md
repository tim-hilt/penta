# Flaky: GestureHarnessTests.aSwipeMidScreenOffTheRowsSwitchesContext

Status: needs-triage

Failed in 2 of 3 full `make test-ios` runs on the iPhone 15 Pro simulator (GestureHarnessTests.swift:13: the context stayed Notes), while the Books Scrubber was in progress; it passes alone and passed in a full run without those changes. Nothing in them touches context swipes, so it's likely load- or order-dependent.
