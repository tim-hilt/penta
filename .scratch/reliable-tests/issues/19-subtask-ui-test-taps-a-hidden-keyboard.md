# testASubtaskIsAddedFromTheSubtasksSection taps keys that are off the screen

Spec: ../spec.md
**ADRs:** none

**Status:** resolved

`TasksUITests/testASubtaskIsAddedFromTheSubtasksSection` fails at `app.keys["C"].tap()` on the iPhone 15 Pro simulator: the key is at y = 1011, below the screen, so the software keyboard is not up. It failed 3 of 3 runs on 2026-12-25, one of them on `d41335ac` without the changes made that day. The simulator does not take the Mac's keyboard (`ConnectHardwareKeyboard` is 0). Not looked into: whether the field gets the focus at all.

## Answer

The field had the focus; the simulator kept the software keyboard minimized, as it had seen a hardware keyboard (`HardwareKeyboardLastSeen`, `AutomaticMinimizationEnabled` in its `com.apple.keyboard.preferences`). Every test that taps keys failed, not only this one. `ConnectHardwareKeyboard` doesn't govern this. `make test-ui`, `test-ios` and `test-ipad` now turn the minimizing off before they run.
