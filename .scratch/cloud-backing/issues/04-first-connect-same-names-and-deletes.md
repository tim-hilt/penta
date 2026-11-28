# 04: First Connect, same names, and edits against deletes

Spec: .scratch/cloud-backing/spec.md
**ADRs:** ADR-0011

**Blocked by:** 03

**Status:** done

**What to build:** Connecting a Device that already has Drawings merges them with the ones in the cloud, losing nothing and duplicating nothing. Two Drawings of the same name with no Sync history between them are one Drawing if they share an Element id (or both are empty) and are merged; otherwise both are kept and the local one takes the next free name ("Sketch 2"). An edit wins over a concurrent delete, and a rename that crosses an edit leaves both Drawings.

- [x] Core: a sameness test for two same-named Drawings: same if they share at least one Element id or both have no Elements
- [x] First Connect with Drawings on both sides: Drawings only on one side are copied across; same-named related ones are merged without a base; unrelated ones are both kept, the local one renamed to the next free name and both Synced
- [x] Two Devices that create the same name offline follow the same rule
- [x] Disconnect then Connect again (Sync state forgotten) merges without duplicating any Drawing, also after both sides changed
- [x] Switching Cloud Provider (simulated with a second directory storage) merges without duplicates
- [x] A Drawing deleted on one side and changed on the other since the last Sync is put back on both sides with the change
- [x] A Drawing deleted on one side and unchanged on the other is deleted on the other
- [x] Renamed on one Device while edited under the old name on another: both the renamed Drawing and the edited one under the old name exist everywhere
- [x] A Drawing deleted while Disconnected comes back on the next Connect (documented, tested)
