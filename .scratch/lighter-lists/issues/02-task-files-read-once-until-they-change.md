# 02: Task files are read once until they change

Spec: .scratch/lighter-lists/spec.md
**ADRs:** ADR-0020, ADR-0021, ADR-0023

**What to build:** Tasks screens get faster on every Device and in the web app, and the lists look exactly as before. The Tasks store keeps each Task file it has read in memory, keyed by the stamp from the folder listing. It reads a file again only when that file is new or its stamp changed. Changes made here, by Sync and by another tool all show. A Tag carried by a Task but missing from the Tags file still comes back (ADR-0023). Repair, pending Closes and Blocked by still apply on every load.

**Blocked by:** 01 (Tasks benchmark)

**Status:** done

- [x] Test double in the store's tests: a `Files` over `MemoryFiles` that counts reads per path
- [x] Listing twice reads each Task file once
- [x] An edit, a Tag change, or a Close and commit here shows in the next listing, and only the changed file is read again
- [x] A file rewritten, removed or added behind the store's back (as Sync does) shows its new state
- [x] Malformed and misnamed files stay out of the lists and aren't read again while unchanged
- [x] A Tag dropped from a replaced Tags file but still on a Task comes back
- [x] Existing store, Filter and Sync tests pass unchanged
- [x] Benchmark before/after numbers recorded under `## Comments` and on the performance benchmarks page
- [x] `make check` passes

## Comments

Tasks screen after one edit, 1,000 Tasks on disk, `make bench` (best of 5, MacBook Air M1): **1.74 s before, 193 ms after**. `Tasks::load` keeps each file's parsed Task by file name and stamp.

Review: a file that can't be read (I/O error) isn't remembered, so the next load reads it again instead of hiding the Task until it changes. The cache keeps only the `Node`; its Tags are `node.task.tags`.
