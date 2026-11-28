# 07: Reorder Subtasks on Apple

Spec: .scratch/subtasks-in-sheet/spec.md
**ADRs:** ADR-0001, ADR-0014, ADR-0021

**What to build:** On Apple devices, Subtasks can be dragged within their Parent's section to change their order, for example to show which to do first. The order is the same one the main list shows. A Subtask never leaves its siblings. The Tasks store in the Rust core moves a Subtask among its siblings, and both bindings expose it.

**Blocked by:** 01

**Status:** done

- [x] The Tasks store moves a Subtask before a sibling, or after its last sibling when none is given; it writes one `position`, never changes the `parent`, and lands a Subtask moved to the end below that sibling's own Subtasks
- [x] Moving before a Task that isn't a sibling is refused with a typed error
- [x] The move is exposed in the Apple bindings and the wasm bindings; the Apple `TasksModel` has `moveSubtask`
- [x] Dragging in the section reorders only among the section's rows
- [x] The new order shows in both the section and the main list
- [x] Rust tests for the move; Swift Testing: a reorder shows in `subtasks(of:)` and `tasks`
