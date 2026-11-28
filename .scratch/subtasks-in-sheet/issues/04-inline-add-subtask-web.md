# 04: Inline Add Subtask on the web

Spec: .scratch/subtasks-in-sheet/spec.md
**ADRs:** none

**What to build:** In the web app's edit dialog, "Add Subtask" works as on Apple: an inline Quick Add field where Enter adds the Subtask and stays ready for the next one.

**Blocked by:** 02

**Status:** done

- [x] Clicking "Add Subtask" shows an inline Quick Add field, focused, with Shortcuts
- [x] Enter adds the Subtask at the end and keeps the field focused and empty; the new row shows above it
- [x] Enter on an empty field, or blur, closes the field without adding
- [x] Folding hides "Add Subtask" too
- [x] Vitest: several Subtasks added in a row keep their order in `subtasks(of)`
