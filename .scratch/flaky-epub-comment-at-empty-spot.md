# ReaderEPUBViewTests comment test fails on iPhone 15 Pro sim

Seen in `make test-ios`: `ReaderEPUBViewTests.addCommentAtAnEmptySpotReportsTheSpotInTheText` (ReaderEPUBViewTests.swift:1004). Passed in a full run on 9 Dec 2026, so maybe flaky. Status: needs-triage

## Comments

- `addCommentOnTextOrAHighlightOrOffTheBookReportsNothing` (ReaderEPUBViewTests.swift:1072, `reported.isEmpty`) failed once in a full `make test-ios`, then passed 4 of 4 runs alone.
