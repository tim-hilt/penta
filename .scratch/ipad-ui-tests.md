# iPad: Tasks UI tests fail on the iPad simulator

Status: needs-triage

`make test-ui SIM="iPad Pro (12.9-inch) (4th generation)" ONLY=pentaUITests/TasksUITests` fails in tests that pass on the iPhone. The causes are in the tests, not the app:

- `testAChipAboveTheKeyboardCompletesTheAtWord`, `testASubtaskFieldShowsTheChipsToo`, `testATaskGetsTheTagsPickedAboveTheKeyboardAndItsShortcutTags`: the iPad keyboard has two "more" keys ("Multiple matching elements").
- `testASubtasksParentOpensOnTopOrGoesBackWhenJustBelow`, `testAFilterIsPushedOnTheFiltersListAndBackLeavesIt`: `app.swipeDown` doesn't close the iPad's form sheet.
- `GalleryFlowUITests.openTab("Tasks")` probably taps the sidebar's Tasks section header, which only folds (not run on iPad).

## Comments

- Seen during context-swipe-transition/03: the full `make test-ui` on the iPad Pro (12.9-inch) 4th gen has 31 failures, mostly `TasksUITests` sheets, the same on the base commit.
- Seen fixing the iPad's folded sidebar at launch: `testAttachOpensThePhotosPicker` fails too, with and without that change. Without it, the three chip tests failed on an assertion instead of on "more".
