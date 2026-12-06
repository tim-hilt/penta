# 09: Sync Tasks

Spec: .scratch/tasks/spec.md
**ADRs:** ADR-0011, ADR-0016, ADR-0020, ADR-0021, ADR-0022

**What to build:** With Cloud Backing Connected, Tasks and their History reach every Device through `penta/Tasks`. Edits to different fields of one Task on two Devices are both kept, different Tags or Blocked by added on two Devices are both kept, and when both changed the same field the newer edit wins. Each Device's History files are transferred as they are, never merged. A Task file removed outside the app is a Delete that wins, as everywhere.

**Blocked by:** 07, 08

**Status:** done

- [x] A `Tasks` merge hook merges three-way against the base: one-side changes win, `tags` and `blocked-by` merge as sets, same-field changes take the newer `updated`; without a base, differing fields take the newer `updated` (tested on bytes)
- [x] It does not transfer unparseable files and keeps only one version
- [x] The `.history` files Sync as their own Context folder, transferred, never merged
- [x] Apple Cloud Backing Syncs both folders; the open list picks up Synced changes
- [x] The Sync engine's tests cover a Tasks folder alongside Drawings and Books
