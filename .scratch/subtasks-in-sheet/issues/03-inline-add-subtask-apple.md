# 03: Inline Add Subtask on Apple

Spec: .scratch/subtasks-in-sheet/spec.md
**ADRs:** ADR-0021

**What to build:** On Apple devices, the last row of the Subtasks section is "Add Subtask". Tapping it turns it into an inline Quick Add field. Return adds the Subtask at the end of the section and keeps the field focused, so many Subtasks can be entered back to back.

**Blocked by:** 01

**Status:** done

- [x] Tapping "Add Subtask" shows an inline Quick Add field in its place, focused; `p1` and `@tag` Shortcuts work
- [x] Return adds the Subtask with the Priority and Tags of its Shortcuts, at the end of its Parent's Subtasks, following its top-level Task's list; the new row shows above the field, which stays focused and empty
- [x] Return on an empty field, or losing focus, turns the field back into the "Add Subtask" row without adding anything
- [x] Adding doesn't open or select the new Subtask, and the sheet stays where it is
- [x] Folding the section hides "Add Subtask" too
- [x] Swift Testing: several Subtasks added in a row keep their order in `subtasks(of:)`
