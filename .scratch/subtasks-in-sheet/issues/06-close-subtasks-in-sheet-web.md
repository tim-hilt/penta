# 06: Done, Revert and Reject in the section on the web

Spec: .scratch/subtasks-in-sheet/spec.md
**ADRs:** none

**What to build:** In the web app's edit dialog, a Subtask can be marked Done at its circle and Reverted, and Rejected from a row menu (right click or long press) that holds only Reject. The toast with Revert shows in the dialog while it's open.

**Blocked by:** 02

**Status:** done

- [x] The circle marks Done and Reverts, as in 05
- [x] A section row's menu has only Reject
- [x] While the dialog is open, the toast shows inside it
- [x] The counter and the main list update
- [x] Vitest: Done, Revert and Reject show in `subtasks(of)` and the counter
