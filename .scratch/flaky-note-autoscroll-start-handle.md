# iPhone: holding the start handle at the top no longer scrolls up to the Title

Status: needs-triage

`make test-ui ONLY=pentaUITests/NoteAutoscrollUITests` (iPhone 15 Pro, iOS 27): `testHoldingTheStartHandleAtTheTopScrollsUp` fails at line 48, "scrolled up to the Title" (`-1.0` < `0.0`). Fails on `fc0855b` too, so it predates the iPad toolbar fix.

Both tests also failed to tap the Body ("Multiple matching elements" for `note-body` among `.any`); the query is now `app.textViews["note-body"]`, which fixed the end-handle test.
