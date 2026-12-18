# Flaky: CommandMenuUITests.testATypedTaskIsAddedWithoutSwitchingContext

Status: needs-triage

Failed once in a full `make test-ui` on the iPhone 15 Pro simulator (CommandMenuUITests.swift:83: no "Task added" within 5 s); it passes alone, and its suite passed 4 of 4 runs right after. The run's result bundle was gone, so it's unknown whether Return didn't reach the field or the confirmation went by unseen.
