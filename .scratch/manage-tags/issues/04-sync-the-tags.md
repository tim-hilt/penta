# 04: Sync the Tags

Spec: .scratch/manage-tags/spec.md
**ADRs:** ADR-0016, ADR-0020, ADR-0023

**What to build:** The Tags and their Tag Colors reach every Device through Cloud Backing. A Tag added on one Device appears on the others. A Tag Color changed on two Devices settles on the newer one. A Delete wins over a Tag Color changed elsewhere. A Tag that another Device put on a Task while this one Deleted it comes back, grey, on that Task only.

**Blocked by:** 02, 03

**Status:** done

- [x] The Tags merge, tested, and symmetric whichever side is local:
- [x]     - three-way per Tag: a Tag added on one side is kept
- [x]     - a Tag Deleted on one side is gone, even if its Tag Color changed on the other
- [x]     - a Tag Color changed on both sides takes the newer `updated`
- [x]     - without a base, both sides' Tags are kept and differing Tag Colors take the newer
- [x] `Tags/` is a Sync folder with this merge hook on Apple and on the web, `penta/Tags` with the Cloud Provider
- [x] Integration test with two Devices: Tags and Tag Colors Sync and merge
- [x] Integration test: a Delete on one Device while the other adds the Tag to a Task, after which the Tag is back, grey, on that Task only
- [x] The Manage Tags page and Tasks lists refresh after a Sync brings Tag changes
