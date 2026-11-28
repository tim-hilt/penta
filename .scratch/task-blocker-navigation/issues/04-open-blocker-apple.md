# 04: Open a Blocker from the edit view (Apple)

Spec: .scratch/task-blocker-navigation/spec.md
**ADRs:** none

**What to build:** On iPhone, iPad and Mac, tapping an Open Blocker in a Task's Blocked by section opens that Blocker's edit view on top, inside the same sheet, to any depth. The native back button, labelled with the previous Task, returns to it, showing its latest saved state. A Closed Blocker stays struck through and can't be tapped. While the Title on top is empty, Back is disabled and Blockers can't be opened. Done (or swiping the sheet away on iOS) closes the whole stack. The list behind stays where it was, even when a Blocker is on the other list. Removing a Blocker stays a separate button.

**Blocked by:** 02

**Status:** in-review

- [x] The TasksModel's edited Task becomes a stack: opening a Blocker pushes it, Back pops, closing empties it; `open(id:)` from a link still resets it to one Task and shows its list
- [x] Opening is refused for a Closed Blocker and while the Title on top is empty (Swift Testing)
- [x] Opening a Blocker on the other list leaves `planning` unchanged (Swift Testing)
- [x] After Back, the previous Task shows its latest saved state, e.g. the Blocker's new Title (Swift Testing)
- [x] A Blocker just added is openable at once
- [x] The sheet's NavigationStack follows the model's stack; Open Blockers are navigation rows, Closed ones plain text; Remove has its own labelled button
- [x] Back is disabled while the Title on top is empty
- [x] Done closes the whole stack
- [ ] Checked by eye on mac and iphone (iPhone: `TasksUITests` opens a Blocker and goes Back, seen by eye; Mac still to check, as the UI tests run on iOS only)
- [x] `make check` passes
