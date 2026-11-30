# 03: Bookmark Covers load in the background

Spec: .scratch/lighter-lists/spec.md
**ADRs:** none

**What to build:** Scrolling the Bookmarks list no longer stutters on Covers. A row shows its placeholder at once. Its Cover is read and decoded off the main thread, then fades in, as Book Covers do in the Gallery. A Cover seen recently shows at once from the in-memory cache. Bookmark Details loads its Cover the same way. Sync and Delete still drop stale Covers.

**Blocked by:** None (can start immediately)

**Status:** done

- [x] `BookmarksModelTests`: the async Cover lookup gives a Cover for a Bookmark with one, none without one or for unreadable bytes, and the cached image on a second call
- [x] No Cover is decoded on the main thread; the synchronous lookup is gone
- [x] Rows and Bookmark Details reload their Cover when their Bookmark changes
- [x] Existing Bookmarks UI tests pass
- [x] `make check` passes

## Comments

Review: `aCoverWhoseBytesCantBeReadIsNone` covers unreadable bytes. `BookmarkCover` owns its placeholder (bookmark symbol, rounded), so Bookmark Details shows it instead of an empty block.
