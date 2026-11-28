# 05: Notes on the web

Spec: .scratch/notes/spec.md
**ADRs:** ADR-0014, ADR-0018, ADR-0030

**Status:** done

**Blocked by:** 04

**What to build:** The behaviour of 04 in the web app: the Notes store through the wasm bindings, `Notes/` in the Origin Private File System, a Notes list and an editor reusing the Description field and the Title field without Quick Add.

- [x] wasm bindings expose the Notes store
- [x] Notes view replaces "Coming soon"; create, edit, discard if empty, Delete with confirmation
- [x] `NotesModel.test.ts` shows the view calling the store
- [x] `make check` passes
