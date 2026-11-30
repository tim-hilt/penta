# 05: Web: Command Menu replaces the list Searches

Spec: ../spec.md
**ADRs:** ADR-0014, ADR-0018

**Status:** ready-for-agent

**Blocked by:** 01

**What to build:** The Notes and Bookmarks list search fields are removed. A Note found by its Body opens scrolled to the first match, highlighted. Wide screens get a "Search or run… ⌘K" field at the top of the Contexts sidebar; at phone widths a search button in the top bar opens the Command Menu as a full-screen layer with the field on top.

- [ ] No search field in the Notes or Bookmarks list; Article Search stays in the Reader
- [ ] A Body match opens its Note scrolled to the match, highlighted
- [ ] The sidebar field opens the panel on wide screens
- [ ] At phone widths the top-bar button opens the full-screen layer, field focused
- [ ] Browser tests replaced or updated for the removed list Searches
- [ ] Checked by eye at wide and phone widths, light and Dark
- [ ] make check passes
