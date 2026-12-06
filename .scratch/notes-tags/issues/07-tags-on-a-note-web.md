# 07: Tags on a Note (web)

Spec: .scratch/notes-tags/spec.md
**ADRs:** ADR-0023, ADR-0035

**Status:** done

**Blocked by:** 03, 06

**What to build:** in the web app, a Note carries Tags as on Apple devices. The editor has a Tags row under the Title with the app's Tag picker and suggestions. List rows show Tag pills in their Tag Colors. Delete a Tag in Settings Removes the Tag from Notes too.

- [x] `penta-web` exposes `addTag`, `removeTag` and `removeTagEverywhere` for Notes, with `tags` on its Note and row types; round-trip test
- [x] Tag picker and pills reused from Tasks / Bookmarks, not copied
- [x] `onTagDeleted` reaches Notes before Tasks forget the Tag
- [x] `NotesModel` tests: add and Remove a Tag, Delete a Tag reaching Notes
- [x] `make check` passes
