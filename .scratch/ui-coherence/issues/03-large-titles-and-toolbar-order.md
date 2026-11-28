# 03: Large titles and one toolbar order on Notes, Drawings, Bookmarks and Books

Spec: .scratch/ui-coherence/spec.md
**ADRs:** none

**What to build:** The first screens of Notes, Drawings, Bookmarks and Books each have a large title naming the Context; pushed screens and sheets keep inline titles. Their trailing toolbars follow one order: the Context's own controls (Tag filter menu, Sort menu), then Search, then the Settings gear last; a missing control leaves no gap. Spec stories 23–26 (Tasks follows in its own ticket).

**Blocked by:** 01

**Status:** done

- [x] Notes, Drawings, Bookmarks and Books show a large title on their first screen on iPhone and iPad
- [x] Their trailing toolbar order is own controls, Search, Settings, checked on each by screenshot
- [x] Search keeps its minimised top-trailing placement
- [x] Pushed screens (Note editor, Article Reader) keep inline titles
- [x] Existing UI tests pass (all but testTagsArePickedInTheirOwnSheet, which also fails on main: see failing-tags-sheet-ui-test-crash.md)
