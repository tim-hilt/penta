# 08: Blocked by

Spec: .scratch/tasks/spec.md
**ADRs:** ADR-0021

**What to build:** In the Task sheet the user marks a Task as Blocked by other Tasks and removes such marks. A Blocked Task is marked in its row while any Task it's Blocked by is Open, and the sheet shows which ones. A Blocked Task can still be Closed. Blocking a Task by itself, its own Parent, its own Subtasks, or in a way that closes a loop is refused.

**Blocked by:** 06

**Status:** done

- [x] The store adds and removes Blocked by, stored as the `blocked-by` block list
- [x] Refused with typed errors: self, own Parent, own Subtask, and a loop (tested)
- [x] Listing flags a Task Blocked while any Task it's Blocked by is Open (tested, including Done and Rejected unblocking)
- [x] A Blocked by pointing at a missing Task is ignored and dropped at the next save; loops left by Sync are tolerated (tested with raw files)
- [x] Apple: the Blocked marker in the row, and adding, listing and removing Blocked by in the sheet
