# Three Tasks UI tests fail on the iPhone 15 Pro simulator without any change

**Status:** done

Found while doing issue 11; they fail the same on the commit before it.

- `testATagIsToggledFromARowsContextMenu`
- `testATagCreatedInTheQuickPickerIsAdded`
- `testTagsArePickedInTheirOwnSheet` (the app dies: "Lost connection to the application")

Run: `make test-ui`, log in `/tmp/penta-ui-test.log`.

The first two asserted the old plain-text Tags line (`health home`); they now look for the pills in the row. The third is `.scratch/failing-tags-sheet-ui-test-crash.md`.
