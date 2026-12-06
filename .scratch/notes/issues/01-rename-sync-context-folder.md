# 01: Rename the Sync engine's Context folder type

Spec: .scratch/notes/spec.md
**ADRs:** ADR-0020

**Status:** done

**Blocked by:** None (can start immediately)

**What to build:** The Sync engine's type for one Context folder to Sync (today `Folder`, with `sync_folders`) is renamed to `ContextFolder`, so that **Folder** keeps its Notes meaning. No behaviour changes.

- [x] The type and its doc comments say Context folder; callers in `penta-cloud`, `penta-bindings`, the wasm bindings and the clients follow
- [x] No other use of "folder" in Sync code means a Notes Folder
- [x] `make check` passes unchanged
