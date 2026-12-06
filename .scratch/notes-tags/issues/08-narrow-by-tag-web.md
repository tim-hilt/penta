# 08: Narrow by Tag (web)

Spec: .scratch/notes-tags/spec.md
**ADRs:** ADR-0035

**Status:** done

**Blocked by:** 04, 07

**What to build:** in the web app, a Tag menu narrows the Notes list exactly as on Apple devices: "All Notes" plus every Tag a Note carries, hidden while there are none. It drops back to "All Notes" when its Tag is gone. A Note created while narrowed starts with that Tag, and Search covers all Notes.

- [x] `penta-web` exposes narrowing and `tagsInUse` for Notes
- [x] `NotesModel` tests: narrowing, create while narrowed, back to "All Notes", Search ignoring narrowing
- [x] Browser test or screenshot checked by eye
- [x] `make check` passes
