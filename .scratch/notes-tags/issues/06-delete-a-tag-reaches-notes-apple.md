# 06: Delete a Tag reaches Notes (Apple)

Spec: .scratch/notes-tags/spec.md
**ADRs:** ADR-0023

**Status:** done

**Blocked by:** 03

**What to build:** Delete a Tag in Manage Tags on Apple devices Removes the Tag from every Note too, as it does for Bookmarks, before Tasks forget it. A Tag Removed from the last Note that carried it keeps existing until it is Deleted.

- [x] Store test: `remove_tag_everywhere` Removes the Tag from every Note and leaves other Tags
- [x] UniFFI exposes it; Manage Tags calls it before Tasks' Delete a Tag
- [x] Apple model test: a Deleted Tag is gone from Notes
- [x] `make check` passes
