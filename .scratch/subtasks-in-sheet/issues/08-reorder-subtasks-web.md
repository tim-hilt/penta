# 08: Reorder Subtasks on the web

Spec: .scratch/subtasks-in-sheet/spec.md
**ADRs:** none

**What to build:** In the web app's edit dialog, Subtasks can be dragged within the section to reorder them, with the same result as on Apple.

**Blocked by:** 02, 07

**Status:** done

- [x] The web `TasksModel` has `moveSubtask` from the core move
- [x] Row dragging, reusing the list's drag behaviour, works only within the section
- [x] The new order shows in both the section and the main list
- [x] Vitest: a reorder shows in `subtasks(of)` and `tasks`
