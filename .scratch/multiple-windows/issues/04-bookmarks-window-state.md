# 04: Bookmarks: Window state split

Spec: .scratch/multiple-windows/spec.md
**ADRs:** ADR-0046

**What to build:** What a Window shows of Bookmarks moves from the shared Bookmarks model into the Window state: the Tag filter, the open Bookmark (its Article) and the Bookmark whose details are shown. The shared Bookmarks model keeps the Bookmarks, Saving, Reading Progress, Markup and the Share handoff. Two Window states each keep their own Tag filter and open Bookmark. Nothing visible changes in the one window.

**Blocked by:** 01

**Status:** ready-for-agent

- [ ] Unit test: two Window states over one Bookmarks model keep their own Tag filter, open Bookmark and details.
- [ ] Unit test: a Bookmark Saved through one Window state shows in the other's list.
- [ ] `BookmarksModelTests` is moved to whichever side owns each behaviour and passes; Bookmarks UI tests pass; `make check` passes.
