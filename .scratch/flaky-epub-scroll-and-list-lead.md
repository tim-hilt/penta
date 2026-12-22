# Two tests fail now and then

**Status:** needs-triage

Each failed once in a full run and passed when run again; the code they test had not changed. Not reproduced, the causes are guesses.

- `ReaderEPUBViewTests.scrollingReportsThePlaceAtTheTopOfTheViewport` (`make test-ios`): `spine == 1 && offset > 0` was false. It waits a fixed 300 ms after scrolling.
- `DescriptionField.browser.test.ts`, "hangs a list item's wrapped lines after its lead" (`make web-test-browser`): `leads[0]` was not above 0. It waits a single animation frame. Passed the 9 runs after.

- [ ] Wait for the condition instead of a fixed time
