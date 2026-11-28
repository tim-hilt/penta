# 07: Manual order and moving

Spec: .scratch/tasks/spec.md
**ADRs:** ADR-0021

**What to build:** The user drags Tasks into their own order among their siblings, and the order is the same on every Device. They can also move a Task under another Task or make a Subtask top-level; the moved Task follows its new top-level Task's Active or Backlog. Moving a Task under its own Subtask is refused.

**Blocked by:** 06

**Status:** done

- [x] Each Task has a fractional `order` key among its siblings; moving rewrites only the moved Task (and its Open Subtasks if its plan changes)
- [x] Equal keys sort by Item ID (tested)
- [x] The store moves a Task to a new Parent or the top level at a given position; moving into its own subtree is refused (tested)
- [x] A moved Task takes its new top-level Task's Active or Backlog and records History if that changed
- [x] Apple: drag to reorder and to move under another Task or out to the top level
