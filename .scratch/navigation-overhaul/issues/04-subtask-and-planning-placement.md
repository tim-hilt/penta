# 04: Where new Subtasks and moved Tasks land

Spec: .scratch/navigation-overhaul/spec.md
**ADRs:** ADR-0021

**What to build:** "Add Subtask" places the new Subtask directly below its Parent, so the user sees where it went. Make Active and Move to Backlog of a top-level Task append it to the end of the other list, followed by its Open Subtasks (any depth) in their current relative order. Creating a top-level Task still appends to the end.

**Blocked by:** 02

**Status:** done

- [x] Create with a Parent lands directly below the Parent (tested)
- [x] Make Active / Move to Backlog appends the Parent then its Open Subtasks in relative order (tested)
- [x] Create without a Parent appends to the end (tested)
- [x] Behaviour visible in both clients without client changes beyond the bindings
