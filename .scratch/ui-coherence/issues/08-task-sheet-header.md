# 08: Task sheet: the header with circle, Title and Priority and Tags buttons

Spec: .scratch/ui-coherence/spec.md
**ADRs:** none

**What to build:** A Task's sheet opens with its circle in the Priority colour beside a large, boxless Title field, the Description below, then one row of glass buttons: Priority (its coloured circle and "P n", a menu of the four Priorities with their circles) and Tags (pills or "Add Tags", opening the Tag picker). Tapping the circle marks the Task Done with the Revert toast, as in the list. Parent, Subtasks and Blocked by follow as today; Blocked by's last row reads "Add Blocker". The Title is no longer repeated in the bar but still labels Back on pushed forms. Saving as you go is unchanged; a Priority picked from the menu Ignores a pending Priority Shortcut. Subtask and Blocker forms look the same. Spec stories 53–64, 68, 69.

**Blocked by:** 06

**Status:** done

- [x] The header row, Description and button row replace the segmented Priority Picker and the old Tags row
- [x] Tapping the circle marks the Task Done; the toast Reverts it (UI test)
- [x] The Priority menu shows coloured circles and saves at once; it Ignores a pending Priority Shortcut
- [x] The `task-title` and `task-tags` identifiers stay; `task-add-blocker` reads "Add Blocker"
- [x] At medium height, a Task with a short Description shows the start of Subtasks (`make screenshot SCREEN=task`)
- [x] Pushed Subtask and Blocker forms use the same layout and keep their Back label
- [x] Existing Task sheet UI tests pass

## Comments

- Medium height checked in review with a short Description: Subtasks start in view.
- The Tag-picker UI tests (`testTagsArePickedInTheirOwnSheet`, `testATagIsToggledFromARowsContextMenu`, `testATagCreatedInTheQuickPickerIsAdded`) fail without this change too; see the existing `.scratch/failing-tags-sheet-ui-test-crash.md` and `flaky-tag-picker-test.md`.
