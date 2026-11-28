# 05: Done, Revert and Reject in the section on Apple

Spec: .scratch/subtasks-in-sheet/spec.md
**ADRs:** none

**What to build:** On Apple devices, a Subtask can be marked Done at its circle (and Reverted the same way) and swiped to Reject, all inside its Parent's sheet. The "Task Done / Task Rejected" toast with Revert shows at the bottom of the sheet while it's open.

**Blocked by:** 01

**Status:** done

- [x] The circle on a Subtask row marks it Done; a pending Done stays in the section, filled, until the Revert window ends; tapping it again Reverts
- [x] Swiping a Subtask row offers Reject; there is no context menu on section rows
- [x] Closing a Subtask that has Subtasks Closes them too, as in the list
- [x] While the edit sheet is open, the toast shows at the bottom of the sheet, not the list's
- [x] The counter and the main list update after Done, Revert and Reject
- [x] Swift Testing: Done, Revert and Reject show in `subtasks(of:)` and the counter
