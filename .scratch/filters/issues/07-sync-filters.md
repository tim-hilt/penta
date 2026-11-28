# 07: Sync Filters

Spec: .scratch/filters/spec.md
**ADRs:** ADR-0020, ADR-0024

**What to build:** Filters reach every Device through Cloud Backing on Apple and the web. Edits to different Filters, or to different fields of one Filter, on two Devices both survive. A field changed on both sides takes the newer `updated`. `places` merges per Task ID, so moves of different Tasks on two Devices both survive. A Delete wins.

**Blocked by:** 05, 06

**Status:** done

- [x] A merge hook for Filter files, tested: per-field three-way merge; `places` per Task ID with the newer side winning for a Task changed on both; no base; results the same whichever side is local
- [x] `Filters/` is one more Sync folder on Apple and the web
- [x] A two-Device Sync test (prior art: the cloud crate's integration Sync tests) covers Filters, including a Delete
- [x] Web Sync test (prior art: the Tasks Cloud Backing test) covers the Filters folder
