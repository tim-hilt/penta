# testASubtaskIsAddedFromTheSubtasksSection taps keys that are off the screen

Spec: ../spec.md
**ADRs:** none

**Status:** needs-triage

`TasksUITests/testASubtaskIsAddedFromTheSubtasksSection` fails at `app.keys["C"].tap()` on the iPhone 15 Pro simulator: the key is at y = 1011, below the screen, so the software keyboard is not up. It failed 3 of 3 runs on 2026-12-25, one of them on `d41335ac` without the changes made that day. The simulator does not take the Mac's keyboard (`ConnectHardwareKeyboard` is 0). Not looked into: whether the field gets the focus at all.
