# 12: Search on the web

Spec: .scratch/notes/spec.md
**ADRs:** none

**Status:** done

**Blocked by:** 08, 11

**What to build:** 11 in the web app: a search field in the Notes list's toolbar, results with Folder and snippet, "No Results for …", opening a result.

- [x] wasm bindings expose Search
- [x] `NotesModel.test.ts` for Search
- [x] `make check` passes

**Review:** checked by eye in Chrome, wide and narrow. The search field was flush with the window's top on wide screens, and a long snippet overflowed its column; both fixed in `web/index.html`.
