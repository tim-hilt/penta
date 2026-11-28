# 03: Parent picker in the Edit sheet

Spec: .scratch/navigation-overhaul/spec.md
**ADRs:** ADR-0021

**What to build:** A Task's Edit sheet has a Parent picker beside Blocked by, listing Open Tasks except the Task and its own Subtasks, plus "None" to make it top-level. Changing the Parent within the same list keeps the Task's place; if the new top-level Task is in the other list, the Task and its Subtasks move there, directly below the new Parent. Works on Apple and web.

**Blocked by:** 02

**Status:** done

- [x] Store operation Set Parent (a Task or none), refused for the Task itself and its Subtree with a typed error (tested)
- [x] Same list: position kept; other list: placed directly below the new Parent, Subtasks following, planning updated and History recorded (tested)
- [x] Bound in UniFFI and wasm
- [x] Apple and web Edit sheets show the picker; candidates covered in `TasksModelTests` and `TasksModel.test.ts`
- [x] `TasksUITests` sets a Parent through the Edit sheet
