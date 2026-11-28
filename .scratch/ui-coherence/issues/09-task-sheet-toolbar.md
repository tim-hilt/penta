# 09: Task sheet: close button and Reject menu

Spec: .scratch/ui-coherence/spec.md
**ADRs:** none

**What to build:** On iPhone and iPad, a Task's sheet has a close button, disabled while the Title is empty, and a "…" menu with Reject. Its Revert toast uses the app's glass instead of a plain material. The Mac keeps its Done button. Spec stories 65–67, 70, 71.

**Blocked by:** 08

**Status:** done

- [x] A `role: .close` button closes the sheet; it is disabled while the Title is empty (UI test)
- [x] "…" › Reject Rejects the Task, with the toast to Revert (UI test)
- [x] The toast in the list and in the sheet is drawn with the glass effect
- [x] The Mac's Done button is unchanged
