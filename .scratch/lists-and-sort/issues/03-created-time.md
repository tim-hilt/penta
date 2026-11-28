# 03: Tasks keep a `created` time

Spec: .scratch/lists-and-sort/spec.md
**ADRs:** ADR-0021, ADR-0024, ADR-0025

**What to build:** New Tasks get `created` (UTC ISO 8601), set once. Existing files without it get it on read, from the Task's History `created` line or else from the file's modification time, keeping `updated`. In a Filter, unplaced Tasks follow the placed ones by `created`, then by Item ID, instead of Active's order.

**Blocked by:** None (can start immediately)

**Status:** done

- [x] Creating a Task writes `created`; later edits never change it
- [x] Existing Tasks get `created` from their History line, or from the modification time if they have none
- [x] A Filter's unplaced Tasks follow its placed ones by `created`
- [x] `make check` passes
