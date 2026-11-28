# 02: The Sync engine as a step machine, with the native app running on it

Spec: .scratch/web-cloud-backing/spec.md
**ADRs:** ADR-0016, ADR-0011, ADR-0012

**Blocked by:** 01

**Status:** in-review

**What to build:** The Sync engine does no I/O. A Sync step yields one request at a time (list the cloud folder; list local Drawings with their stamps; read a local Drawing; read, write or forget Sync state for a name; download, upload or delete a blob; write, rename or delete a local Drawing only if it still holds the expected bytes) and is handed each result; it ends with the outcome (changed names, error, access lost, storage full) and reports progress between requests. Every rule of today's engine moves into it unchanged. The native `sync_step` and `SyncLoop` become runners answering its requests with file access and the storage, so the native app Syncs exactly as before. Lives outside the `native` feature.

- [x] The step machine holds every Sync rule: per-name decision, merge with base, upload onto the base, first meeting with the sameness test and the next free name, edit wins over delete, skipping unparseable files, healing overwritten uploads, idle polls costing one listing, settled stamps
- [x] The local stamp is an opaque string with a modification time supplied by the client; the native client's is inode, modification time and size
- [x] The native Sync state keeps its on-disk layout, so existing Devices keep their history
- [x] The existing Sync, problems and Sync loop tests pass unchanged; `sync_step`, `sync_step_reporting` and `SyncLoop` keep their signatures; the bindings and the Swift client don't change
- [x] The Sync loop's schedule and status are public for clients that drive time themselves
- [x] The step machine and schedule build without `native` for `wasm32-unknown-unknown`
