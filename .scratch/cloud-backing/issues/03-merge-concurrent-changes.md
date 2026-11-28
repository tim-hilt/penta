# 03: Merge concurrent changes Element by Element

Spec: .scratch/cloud-backing/spec.md
**ADRs:** ADR-0011, ADR-0009, ADR-0003

**Blocked by:** 02

**Status:** done

**What to build:** A Drawing changed on two Devices while they were apart, or on a Device and in the cloud folder (e.g. by excalidraw.com), ends up with both sets of changes on every Device. The merge is a pure function in the core, matching Excalidraw's `reconcileElements`, used by the Sync engine for every Drawing changed on both sides since the last Sync.

- [x] Core: merging (last-Synced bytes or none, local bytes, remote bytes) gives the merged bytes; Elements matched by id, the higher `version` wins, ties broken by `versionNonce` exactly as upstream `reconcileElements`
- [x] Erased Elements stay as `isDeleted` and merge like any other version; an erase on one side and edits to other Elements on the other both survive
- [x] The `files` map is the union by id
- [x] `appState` is merged key by key against the last-Synced bytes, the remote winning when both changed a key (and when there is no last-Synced state)
- [x] The merged Elements are ordered by fractional index as Excalidraw orders reconciled Elements, colliding indices fixed
- [x] Other top-level members and unknown Element properties are kept (ADR-0003)
- [x] The merge is deterministic and order-independent: any order, any number of times, gives the same bytes
- [x] Sync engine: a Drawing changed on both sides is merged and the result written to both sides; afterwards it is the last-Synced state
- [x] A Device whose upload was overwritten by another Device's (no conditional write) writes its newer Elements again on the next step; all Devices converge
- [x] A Drawing whose file can't be parsed (on either side) is skipped and left as it is on both sides
- [x] Tests in the engine's multi-Device setup cover each of the above as visible folder contents
