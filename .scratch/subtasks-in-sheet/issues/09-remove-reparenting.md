# 09: Remove re-parenting everywhere

Spec: .scratch/subtasks-in-sheet/spec.md
**ADRs:** ADR-0001, ADR-0014, ADR-0021

**What to build:** Subtasks can only be created from their Parent's Subtasks section. On Apple and the web, the "Add Subtask" context-menu entry, the Parent picker or select, and the New Subtask sheet or dialog mode are gone, so a Task's Parent is set only when it is created. Setting a Parent and the Parent candidates query are removed from the core, the bindings and both models.

**Blocked by:** 03, 04

**Status:** done

- [x] No row context menu offers "Add Subtask"; the edit view has no Parent picker or select
- [x] The New Subtask sheet on Apple and the New Subtask mode of the web dialog are deleted; New Task only creates top-level Tasks
- [x] `set_parent` and `parent_candidates` are gone from the Tasks store, both bindings and both `TasksModel`s, with their tests; typed errors only they used go too
- [x] The repair on read (orphaned Subtask becomes top-level, Parent cycle cut) and its tests stay
- [x] UI tests that used the Parent picker or the context menu use the section's "Add Subtask"
- [x] Story 41 and the context-menu "Add Subtask" in `.scratch/tasks/spec.md`, and the New Subtask part of story 38 in `.scratch/task-blocker-navigation/spec.md`, are marked superseded by `.scratch/subtasks-in-sheet/spec.md`
