# 06: Favorites in the bar (Apple)

Spec: .scratch/filters/spec.md
**ADRs:** ADR-0024

**What to build:** The user marks a Filter as a Favorite, or unmarks it, in the Filters list. The Tasks bar reads Active · Backlog · Favorites · Filters, with Favorites in the Filters list's order. Choosing a Favorite shows its Tasks directly. On iPhone and iPad the bar scrolls sideways when entries don't fit; on the Mac the toolbar's own overflow takes them. Each Device remembers its last list (Active, Backlog, the Filters list or a Filter) and opens Active if that Filter was Deleted.

**Blocked by:** 03

**Status:** in-review

- [x] Tasks store, tested: set and clear Favorite, stored as `favorite` in the Filter file
- [x] Bindings expose it
- [x] Apple: the bar replaces today's two-segment picker with the entries above, scrolling on iPhone and iPad, toolbar overflow on the Mac
- [x] The last list is stored per Device; a Deleted Filter falls back to Active
- [x] Model tests cover bar entries and order, remembering the last list and the fallback
- [x] Checked by eye with `make screenshot` on iPhone (many Favorites), iPad and Mac (Mac: window capture fails, even on `SCREEN=tasks`, also in the review; still to be checked by hand)
