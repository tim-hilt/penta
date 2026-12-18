# Flaky: ReaderEPUBViewTests.aLinkToAFarChapterLandsOnItsAnchor

Status: needs-triage

Fails intermittently on the iOS simulator (ReaderEPUBViewTests.swift:1205, `abs(top) < 2`), with and without unrelated changes.

## Comments

- Also seen failing at `reader.backPlace == start` (end of the test) in a full `ReaderEPUBViewTests` run on the iOS simulator; passed 4 of 4 runs alone right after.
