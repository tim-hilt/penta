# 05: Backlog becomes a Tag, and Filters see every Open Task (migration)

Spec: .scratch/lists-and-sort/spec.md
**ADRs:** ADR-0019, ADR-0021, ADR-0024, ADR-0025, ADR-0026

**What to build:** User stories 4, 6, 7, 10, 11 and 54–60. On first open, each Device migrates once (recorded in the Device folder):

- A `backlog` state adds the Tag `backlog`.
- `state`, `position` and `order` are dropped from Task files.
- `done` and `rejected` files are Deleted.
- The Favorites All Tasks (`*`), Active (`!@backlog`) and Backlog (`@backlog`) are created with fixed IDs, in that order. Their places come from the old orders; All Tasks shows Active's order, then Backlog's.
- Each existing Filter's Query becomes `(<query>) & !@backlog`, and its order shown is written as its places.

From then on, Filters match every Open Task, and `create_subtask` copies the Parent's Tags. Until tickets 06 and 07, the Active and Backlog lists and "Move to Backlog" / "Make Active" that the apps use are kept, computed from the Tag `backlog`.

**Blocked by:** 01, 02, 03

**Status:** done

- [x] Legacy files are rewritten as described, keeping `updated`; Closed ones are Deleted
- [x] The three Filters exist with the old orders; existing Filters show the same Tasks in the same order
- [x] The migration runs once per Device: a Filter Deleted afterwards doesn't come back
- [x] Two Devices migrating before they Sync end with one set of the three Filters
- [x] Filters show Backlog Tasks when their Query matches them
- [x] A new Subtask carries its Parent's Tags; later changes to the Parent's Tags leave the Subtask's alone
- [x] Apple and the web still work unchanged
- [x] `make check` passes
