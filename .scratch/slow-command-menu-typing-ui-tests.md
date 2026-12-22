# CommandMenuUITests time out while typing

Status: needs-triage

On the iPhone 15 Pro simulator (iOS 27), `testATypedTaskIsAddedWithoutSwitchingContext` exceeded the 1-minute limit in 2 of 3 runs, `testCommandFInTheNotesListOpensTheMenuThatFindsANoteByItsBody` in 1 of 3.

XCUITest takes the menu (`.isModal`) for an alert and runs its interruption handling before each key tap: about 2 s per key, up to 12 s on a busy machine. The first test types 12 letters.

Possible fixes: tap the keys in a way that skips the handling, or type fewer letters.
