# 11: Apple: Command Menu replaces the list Searches

Spec: ../spec.md
**ADRs:** ADR-0001

**Status:** in-review

**Blocked by:** 05, 07

**What to build:** The Notes, Bookmarks and Library Search fields are removed; ⌘F in those lists opens the Command Menu. A Note found by its Body opens scrolled to the match, highlighted. A "Search or run… ⌘K" field sits at the top of the Contexts sidebar on Mac and iPad.

- [x] No search field in the Notes, Bookmarks or Books list; Article Search and Book Search stay in the Reader
- [x] ⌘F in those lists opens the Command Menu
- [x] A Body match opens its Note scrolled to the match, highlighted
- [x] The sidebar field opens the panel
- [x] UI tests for the removed list Searches replaced or updated
- [x] make check passes
