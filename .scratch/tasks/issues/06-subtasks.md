# 06: Subtasks

Spec: .scratch/tasks/spec.md
**ADRs:** ADR-0021

**What to build:** "Add Subtask" in the context menu creates a Task under another. Subtasks are shown indented under their Parent, and a Parent's Subtasks can be collapsed and expanded. A Subtask follows its top-level Task between Active and the Backlog, getting History entries of its own, and can't be made Active by itself. Closing a Parent Closes its Open Subtasks the same way under one toast, and Revert brings them all back. Closed Subtasks are shown struck through under their Open Parent. Broken structure from outside the app is repaired when read.

**Blocked by:** 05

**Status:** done

- [x] The store creates a Subtask under a Parent; it takes its top-level Task's Active or Backlog
- [x] Making a top-level Task Active or moving it to the Backlog rewrites its Open Subtasks and records History for each (tested)
- [x] Making a Subtask Active by itself is refused with a typed error
- [x] Closing a Parent is one pending change with its Open Subtasks; Revert restores all (tested)
- [x] Listing returns a tree; Closed Subtasks under an Open Parent are included, marked Closed
- [x] Repair on read, tested with raw files: an orphan becomes top-level, a Parent cycle is cut at the smallest Item ID, a Subtask's Active/Backlog follows its top-level Task's
- [x] Apple: indented, collapsible Subtasks, struck-through Closed Subtasks, Add Subtask in the context menu
