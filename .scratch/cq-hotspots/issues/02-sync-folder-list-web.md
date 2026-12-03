# 02: The web app's Cloud Backing loops over the Sync folders

Spec: .scratch/cq-hotspots/spec.md
**ADRs:** ADR-0014, ADR-0016, ADR-0020, ADR-0034

**What to build:** Point 1, web half; `.scratch/sync-folder-list/spec.md` is authoritative. Given the credentials and the time, the wasm bindings return every Sync folder in one call: its protocol, step, local path, state name and the Contexts it tells. They replace the per-Context `WebDavProtocol` and `SyncRun` constructors and the matching methods of the Core interface. Cloud Backing keeps its file folders, Sync states and `.incoming` flags in maps, and its step and Connect check become loops. The Drawings folder stays the one special case. In the web app, a Highlight Colors change from another Device now reaches Bookmarks.

**Blocked by:** 01

**Status:** ready-for-agent

- [ ] New web test: a Colors change reaches Bookmarks (prior art: `CloudBackingThemes.test.ts`)
- [ ] Every `CloudBacking*.test.ts` suite passes unchanged
- [ ] The Core interface and Cloud Backing have no per-Context Sync methods or fields left
- [ ] `make check` passes
