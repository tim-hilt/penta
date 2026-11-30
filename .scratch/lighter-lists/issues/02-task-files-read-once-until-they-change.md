# 02: Task files are read once until they change

Spec: .scratch/lighter-lists/spec.md
**ADRs:** ADR-0020, ADR-0021, ADR-0023

**What to build:** Tasks screens get faster on every Device and in the web app, and the lists look exactly as before. The Tasks store keeps each Task file it has read in memory, keyed by the stamp from the folder listing. It reads a file again only when that file is new or its stamp changed. Changes made here, by Sync and by another tool all show. A Tag carried by a Task but missing from the Tags file still comes back (ADR-0023). Repair, pending Closes and Blocked by still apply on every load.

**Blocked by:** 01 (Tasks benchmark)

**Status:** ready-for-agent

- [ ] Test double in the store's tests: a `Files` over `MemoryFiles` that counts reads per path
- [ ] Listing twice reads each Task file once
- [ ] An edit, a Tag change, or a Close and commit here shows in the next listing, and only the changed file is read again
- [ ] A file rewritten, removed or added behind the store's back (as Sync does) shows its new state
- [ ] Malformed and misnamed files stay out of the lists and aren't read again while unchanged
- [ ] A Tag dropped from a replaced Tags file but still on a Task comes back
- [ ] Existing store, Filter and Sync tests pass unchanged
- [ ] Benchmark before/after numbers recorded under `## Comments` and on the performance benchmarks page
- [ ] `make check` passes
