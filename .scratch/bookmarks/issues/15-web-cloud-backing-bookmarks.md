# 15: Web Cloud Backing for Bookmarks

Spec: .scratch/bookmarks/spec.md
**ADRs:** ADR-0016, ADR-0020, ADR-0031, Bookmarks ADR-0002

**Status:** done

**Blocked by:** 10, 12

**What to build:** The web Sync runner carries the `Bookmarks` folder (`.md` files, images, state files) and the shared palette file, using the merge hook from 10. Sync state is kept under the web's per-Context state. Progress and status cover it with the other Contexts.

- [x] `CloudBackingBookmarks.test.ts` like `CloudBackingNotes.test.ts`: a Bookmark Saved in the web app reaches another Device with its images and Markup, and back
- [x] The palette Syncs between web and Apple
- [x] `make check` passes
