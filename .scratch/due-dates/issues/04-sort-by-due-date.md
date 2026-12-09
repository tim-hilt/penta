# 04: Sort by Due date

Spec: .scratch/due-dates/spec.md
**ADRs:** ADR-0025

**What to build:** Due date is a second Sort key beside Priority, Ascending or Descending, with undated Tasks last either way, offered in a Filter's Sort control on Apple. Tasks with the same Sort key keep their Manual order, Subtasks of one Parent their Subtask order, and dragging a Task to a different Sort key still puts the Filter in Manual order.

**Blocked by:** 01

**Status:** ready-for-agent

- [ ] Ascending and descending, undated last in both
- [ ] Ties keep Manual order
- [ ] Subtasks of one Parent keep their Subtask order
- [ ] The key is selectable in the Filter's Sort control on Apple
