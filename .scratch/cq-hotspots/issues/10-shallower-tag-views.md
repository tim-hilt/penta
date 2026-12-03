# 10: Shallower Tag Picker and share Tags field

Spec: .scratch/cq-hotspots/spec.md
**ADRs:** none

**What to build:** Point 4. The Tag Picker and the share extension's Tags field nest 6 levels deep. Pull their inner levels out into small named subviews, so each level reads alone. Nothing on screen changes.

**Blocked by:** None (can start immediately)

**Status:** done

- [x] `cq functions --by nesting` no longer lists either above 4
- [x] The Tag Picker tests and the Tasks and Bookmarks UI tests pass
- [x] `make check` passes

## Comments

Review: `TagPicker.body` still nested 5 (its toolbar); the toolbar moved into `leaveButton`.
