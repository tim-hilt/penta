# 02: Priority from a row's menu on the web

Spec: .scratch/quick-properties/spec.md
**ADRs:** ADR-0001, ADR-0027

**What to build:** In the web app, right click or long press on a Task row opens a menu that starts with the four Priorities as a horizontal row of coloured circles, with the current one checked. Then comes a divider, then Reject. One click sets the Priority and saves it at once. Subtask rows in the edit dialog get the same menu.

**Blocked by:** None (can start immediately)

**Status:** done

- [x] `TasksModel.setPriority(task, priority)` sets only the Priority of the Task as saved now. It keeps the other fields, writes nothing when the Priority is unchanged, and leaves the dialog stack's state alone
- [x] `RowMenu` gains an entry kind for a horizontal group of choices. It can be reached by keyboard (arrow keys, Enter) and by click, marks the checked choice, and has an accessible label for each choice
- [x] The palette shows circles in the Priority colours, labelled "P1" to "P4", then a divider, then Reject, on Filter rows and on Subtask rows in the edit dialog
- [x] A row whose Done is pending has no menu, as now
- [x] Vitest: Priority set, other fields kept, no write when unchanged, row moves in a Sorted Filter, Subtask changed while the Parent's dialog is open
- [x] Browser test: the palette entry by click and by keyboard
- [x] Checked by eye with the playwright-cli skill against the dev server
