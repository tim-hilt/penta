# 01: Reading Progress saves without reloading the library

Spec: .scratch/article-reader-performance/spec.md
**ADRs:** Bookmarks ADR-0002

**What to build:** When scrolling in the Reader comes to rest, Reading Progress is saved without a hitch: the model updates only the Bookmark it saved, instead of reloading every Bookmark, Tag and Search result. The core's save reads the Bookmark's file once instead of three times.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] Core test: saving Reading Progress still clamps to the Article's length and gives back the updated Bookmark
- [ ] `BookmarksModelTests`: after saving Reading Progress, the Bookmark in the list has the new progress, and the list, Tags in use and Search results aren't read again
- [ ] `make check` passes
