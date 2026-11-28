# 01: Priority from a row's menu on Apple

Spec: .scratch/quick-properties/spec.md
**ADRs:** ADR-0001, ADR-0027

**What to build:** On Apple devices, long press or right click on a Task row opens a menu that starts with the four Priorities as a horizontal palette of coloured circles, with the current one selected. Then comes a divider, then Reject. One tap sets the Priority and saves it at once. In a Sorted Filter, the row moves to its new place with an animation. Subtask rows in a Parent's sheet get the same menu.

**Blocked by:** None (can start immediately)

**Status:** in-review

- [x] `TasksModel.setPriority(task, priority)` sets only the Priority of the Task as saved now. It keeps the Title, Description and Tags, writes nothing when the Priority is unchanged, and leaves the edit stack's state alone
- [x] The row's context menu shows a `.palette` Picker of four filled circles in the row-circle colours, labelled "P1" to "P4" for accessibility, with the current Priority selected. Then a divider, then Reject
- [ ] If macOS menus draw the circles in one colour only, the Mac palette shows the "P1" to "P4" text instead (checked with `make screenshot DEVICE=mac SCREEN=tasks`)
  - Not checked: the screen was locked, so no Mac screenshot. The circles now use `tint`, which Apple documents for coloured palette symbols on macOS too; iOS shows the colours (checked in the UI test's screenshot). Text labels not added.
- [x] A row whose Done is pending has no context menu
- [x] Subtask rows in a Parent's sheet have the same menu. Changing a Subtask's Priority there leaves the Parent's form, including an unsaved Title, as it is
- [x] A row moving in a Sorted Filter is animated
- [x] Story 30 of `.scratch/subtasks-in-sheet/spec.md` points to this spec, and the "no context menu" comment beside the Subtask rows is gone
- [x] Swift Testing: Priority set, other fields kept, no write when unchanged, row moves in a Sorted Filter, Subtask changed while the Parent's form is open
- [x] UI test: set a Priority from a row's context menu (green on the iPhone simulator; the suite failed before because opening a Task's sheet crashed, fixed in `MarkdownEditor.swift`)
