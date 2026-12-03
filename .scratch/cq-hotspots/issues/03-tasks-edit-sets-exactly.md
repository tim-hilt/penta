# 03: Saving a Task's sheet writes it once, the same on every Device

Spec: .scratch/cq-hotspots/spec.md
**ADRs:** ADR-0001, ADR-0014, ADR-0021, ADR-0023, ADR-0036

**What to build:** Point 2, Tasks edit; `.scratch/exact-item-edits/spec.md` is authoritative. The Tasks store's `edit` sets the Title, Description, Priority and the full list of Tags exactly, in one write:

- the Title is trimmed, and an empty one keeps the saved Title
- an invalid Tag saves nothing
- nothing is written when nothing differs

The Tag-list rule (keep order, append new, validate all, report what was added) lives once in the shared base crate. Both bindings expose the new `edit`. The Swift and TS Tasks models pass the user's values straight through. `setPriority`, `toggleTag` and the Quick Add commit fill in the saved values.

**Blocked by:** None (can start immediately)

**Status:** in-review

- [x] Store tests (test first): set Tags removes, adds and keeps order in one write; no write when unchanged; an invalid Tag saves nothing; an empty Title keeps the saved one; Relevance counts only added Tags
- [x] One test per platform: a Title with surrounding spaces is saved trimmed
- [x] Neither client model compares saved and wanted Tags any more
- [x] `TasksModelTests`, `TasksModel.test.ts` and `TasksUITests` pass
- [x] `make check` passes
