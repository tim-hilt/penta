# 04: Remove the History, Device ID and Device cache

Spec: .scratch/lists-and-sort/spec.md
**ADRs:** ADR-0020, ADR-0021, ADR-0022, ADR-0026

**What to build:** User stories 53 and 61. The app no longer writes or Syncs the History. `Tasks/.history/` is Deleted on each Device, which then Syncs that Deletion. The Device ID (which only named History files) and the Device cache of Task files (which only kept Closed Tasks out of memory) go, in the core, the bindings, Apple and the web. `.scratch/tasks/issues/15-web-closed-tasks-cost.md` becomes moot; mark it `wontfix` with a comment.

**Blocked by:** 01, 03

**Status:** done

- [x] No History lines are written; the History folder isn't among the Sync folders on Apple or the web
- [x] `Tasks/.history/` is Deleted on launch
- [x] The Tasks store opens without a Device ID or a cache, on Apple and the web
- [x] `make check` passes
