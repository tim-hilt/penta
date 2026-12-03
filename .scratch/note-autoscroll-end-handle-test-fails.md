# NoteAutoscrollUITests.testHoldingTheEndHandleAtTheKeyboardScrollsDown fails

**Status:** needs-triage

Fails on iPhone 15 Pro ("scrolled down well past the screen", NoteAutoscrollUITests.swift:58), also without the iPhone tab bar controller change (found on 03). Passes: `testHoldingTheStartHandleAtTheTopScrollsUp`.

Also: on iPad Pro (12.9-inch) 4th gen, 31 UI tests fail on the base commit (mostly `TasksUITests` sheets); the list is the same with and without the 03 change.
