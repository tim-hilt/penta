# 12: Polish: in-app browser for Bookmarks and Settings labels

Spec: .scratch/ui-coherence/spec.md
**ADRs:** none

**What to build:** A Bookmark without an Article opens in an in-app browser instead of leaving for Safari. Settings reads cleanly: no "Common" header; Books settings don't repeat "Page Style"; Reset Page Colors is a proper row; the Highlight Colors' "+" flows with the swatches; Cloud Backing's row labels line up; Settings › Tags labels the Relevance. Spec stories 85–91.

**Blocked by:** None (can start immediately)

**Status:** done

- [x] Opening a Bookmark without an Article uses `openURL(_:prefersInApp: true)`
- [x] Each Settings fix above is visible in `make screenshot SCREEN=settings` and its pushed screens
- [x] Existing Settings and Bookmarks tests pass
