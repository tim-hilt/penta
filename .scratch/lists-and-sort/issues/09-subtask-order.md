# 09: Subtask order (core and Apple)

Spec: .scratch/lists-and-sort/spec.md
**ADRs:** ADR-0021, ADR-0024, ADR-0025

**What to build:** User stories 34 and 38–43 on Apple. A Subtask's `subtask-position` is its fractional key among its siblings; the migration numbers it from the siblings' old order. The sheet lists Subtasks in Subtask order and drags them there, and new Subtasks go to the end. In a Filter, the rows a Parent's Subtasks take are refilled with them in Subtask order. A Filter drag that passes a sibling also moves the Subtask in its Subtask order, to just after the last sibling it now follows (or before the first).

**Blocked by:** 05

**Status:** done

- [x] Dragging in the sheet rewrites only the moved Subtask (or those sharing a key), and the order Syncs
- [x] A Filter showing several siblings shows them in Subtask order, in the rows the Filter gives them
- [x] A Filter drag passing a sibling changes the Subtask order, which the sheet and other Filters follow; one passing none changes only that Filter
- [x] Legacy Subtasks keep their old relative order
- [x] `make check` passes
