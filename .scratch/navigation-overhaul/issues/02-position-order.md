# 02: One manual order per list (`position`)

Spec: .scratch/navigation-overhaul/spec.md
**ADRs:** ADR-0020, ADR-0021

**What to build:** Any Task can be dragged anywhere in its Active or Backlog list, a Subtask above its Parent or among another Parent's Subtasks included; reordering never changes the Parent. Dragging only reorders on both clients: the Apple row's drop onto a Task and the web's "drop under" go. Existing Tasks keep their current order through a one-time migration from `order` to the new `position` key. This is a breaking file format change (`feature!:`).

**Blocked by:** 01

**Status:** done

- [x] Front matter key `position` (fractional, whole list, ties by Item ID) replaces `order`; a move rewrites only the moved Task (tested)
- [x] Move takes "before a Task" or "at the end" only; the store's and bindings' move with a new Parent goes
- [x] Raw files with only `order` (nested, several levels, ties) list in today's tree order, then carry `position` and no `order`; a second open rewrites nothing; mixed folders work (tested)
- [x] The Device cache stores `position` instead of `order`
- [x] The merge hook merges `position` as a scalar (one byte-level test)
- [x] Apple: reordering via the `List`'s move only, row drag/drop removed; web: row drag keeps only before-row and at-the-end
- [x] ADR-0021 amended with `position` and its meaning
- [x] `.scratch/tasks/spec.md` stories 9, 10, 12 and the drag part of 43 marked superseded by this spec
