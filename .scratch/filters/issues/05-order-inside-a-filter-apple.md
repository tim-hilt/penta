# 05: Order inside a Filter (Apple)

Spec: .scratch/filters/spec.md
**ADRs:** ADR-0024

**What to build:** Dragging a Task inside a Filter gives that Filter its own order, leaving Active's order and other Filters' orders alone. Tasks without a place show after the placed ones, in Active's order. The first drag gives every Task shown a place in one write. Whenever the Filter's file is written, places of Tasks it no longer shows are dropped, so a Task that matches again starts at the end.

**Blocked by:** 01, 02

**Status:** done

- [x] Filter files carry `places`, a block list of `<task-id> <position>` (ADR-0024)
- [x] Tasks store, tested: move a Task before another in a Filter or to the end; placed Tasks first, then unplaced ones in Active's order; the first move places every Task shown; places dropped on write for Tasks no longer shown; Active's order and Task files untouched
- [x] Bindings expose the move
- [x] Apple: `onMove` in a Filter's list calls the Filter move
- [x] Model tests cover moving in a Filter and a Task leaving and rejoining it
