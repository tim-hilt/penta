# 09: One folder per Context, Sync over Context folders

Spec: .scratch/contexts/spec.md
**ADRs:** ADR-0003, ADR-0011, ADR-0012, ADR-0016

**Blocked by:** 03

**Status:** in-review

**What to build:** Drawings live in a `Drawings` folder: in Documents on Apple, in OPFS on the web, and in `penta/Drawings/` with the Cloud Provider. The Sync engine Syncs a set of Context folders, each matched with its folder in the cloud and with its own merge hook (Drawings: the per-Element merge); Sync state is kept per Context folder; progress and status cover all folders together. A new ADR records one visible folder per Context and one engine with per-Context merge hooks, superseding parts of ADR-0003 and ADR-0011.

**Risky: extra testing.** This rewrites a working engine.

1. Before changing anything, run the existing multi-Device Sync, problems and rclone WebDAV tests and keep them green throughout; the only allowed edit to them is the folder path.
2. Add a characterization test that Syncs a realistic set of Drawings (images, renames, concurrent edits) across three Devices on the old engine, records the resulting files, and asserts the new engine produces the same files under `Drawings/`.
3. Run the full multi-Device scenarios with a second Context folder present (opaque files, no merge), to prove folders never leak into each other.
4. Check idle polls cost exactly one listing per folder, with a counting storage.
5. Run the web app's Cloud Backing Vitest suite against the real wasm.
6. Do a manual end-to-end Sync between the Mac app, the iOS simulator and the web app against the self-hosted WebDAV server.

- [x] Drawings are stored in `Drawings/` locally on both clients and in `penta/Drawings/` in the cloud
- [x] The engine takes several Context folders with merge hooks; a folder's files never reach another folder
- [x] Progress and status report all folders together
- [x] Existing Sync, problems and WebDAV tests pass with only the folder path changed
- [x] Characterization test: three-Device scenario gives identical results on the old and new engine
- [x] Multi-folder scenarios and per-folder idle-poll counting tests
- [x] Web Cloud Backing tests pass against the real wasm
- [ ] Manual end-to-end Sync across Mac, iOS simulator and web noted in the ticket's comments
- [x] ADR: one folder per Context, one Sync engine


## Comments

- Characterization: `fixtures/realistic-drawings.json` was recorded from the old engine before the rewrite; `three_devices_with_a_realistic_set_of_drawings_end_with_the_recorded_files` and the multi-folder variant assert the same files.
- The existing `sync.rs`/`problems.rs` integration tests are untouched; the WebDAV tests (real `rclone`) only gained the `Drawings` context argument and folder path.
- Not done by hand: the manual end-to-end Sync across Mac app, iOS simulator and web app against the self-hosted WebDAV server. Covered meanwhile by the rclone WebDAV tests, `make test` (Mac) and `make web-test` (real wasm). Still to do by a human.
- Existing Drawings in Documents' root and in `penta/` are not migrated; move them into `Drawings/` by hand.
- Review: the web kept its Sync state in `Cloud/state`, whose names from the old `penta` folder made the first step after this change delete every local Drawing. It now lives in `Cloud/state/Drawings`, per Context folder like Apple's `Sync/Drawings`.
