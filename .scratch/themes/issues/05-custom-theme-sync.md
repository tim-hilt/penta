# 05: Custom Theme sync in the shared Rust layer

Spec: ../spec.md
**ADRs:** ADR-0038

**Status:** ready-for-agent

**Blocked by:** 04

**What to build:** Custom Themes sync through Cloud Backing as one file per Theme: last-writer-wins per whole Theme, deletions through the cloud crate's existing delete mechanism. The web app syncs them; the chosen Theme stays per Device.

- [ ] A Theme made on one Device appears on another
- [ ] Concurrent edits resolve to the latest; a deletion does not resurrect
- [ ] A Theme deleted elsewhere makes this Device fall back to Excalidraw
- [ ] The chosen Theme is not synced
- [ ] Rust tests in source cover round-trip, concurrent edit, deletion
