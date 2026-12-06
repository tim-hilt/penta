# ShowDimensionsTests.theChoiceIsKeptForTheNextLaunch fails

Status: needs-triage

`make test-ios ONLY=pentaTests/ShowDimensionsTests` fails on a clean `main` (seen 30 Nov 2026):
`ShowDimensionsTests.swift:35`: `first.controller.showDimensions` is still false right after
`first.controller.setShowDimensions(true)`.

## Comments
