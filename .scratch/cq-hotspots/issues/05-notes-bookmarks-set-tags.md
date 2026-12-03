# 05: Notes and Bookmarks set their Tags in one write

Spec: .scratch/cq-hotspots/spec.md
**ADRs:** ADR-0014, ADR-0023, ADR-0036

**What to build:** Point 2, Notes and Bookmarks; `.scratch/exact-item-edits/spec.md` is authoritative. The Notes and Bookmarks stores get "set Tags", using the shared Tag-list rule from 03: one write, all or nothing on an invalid Tag, new Tags joining the Tags file. Both bindings expose it. The four client models' `setTags` loops (Swift and TS, Notes and Bookmarks) become one call each.

**Blocked by:** 03

**Status:** ready-for-agent

- [ ] Store tests (test first) for each Context: removes, adds and keeps order in one write; no write when unchanged; an invalid Tag saves nothing
- [ ] The web Notes model no longer documents a half-applied Tags change
- [ ] `NotesModelTests`, `BookmarksModelTests`, `NotesModel.test.ts`, `BookmarksModel.test.ts` and the Notes and Bookmarks UI tests pass
- [ ] `make check` passes
