# 05: Plain lists and one accent for row actions

Spec: .scratch/ui-coherence/spec.md
**ADRs:** none

**What to build:** The Notes and Bookmarks lists are plain, like Tasks, Filters and Settings › Tags, so a row swiped to Delete keeps its shape throughout the animation. Edit and Tags swipe actions, and their context menu counterparts, use the app's accent instead of blue or indigo; Delete stays red, Favorite yellow. Spec stories 27, 28, 34, 35.

**Blocked by:** None (can start immediately)

**Status:** done

- [x] Notes and Bookmarks lists use the plain style on every platform
- [x] Swiping a Note or a Bookmark to Delete shows no corner jump (checked by eye on iPhone)
- [x] No row action in Filters, Bookmarks, Tasks or Settings › Tags is tinted blue or indigo
- [x] Existing UI tests pass
