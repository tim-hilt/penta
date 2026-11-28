# 14: Bookmarklet

Spec: .scratch/bookmarks/spec.md
**ADRs:** ADR-0018, ADR-0033

**Status:** in-review

**Blocked by:** 12

**What to build:** A bookmarklet, offered for copying in the web app's Bookmarks view (e.g. its empty state or Settings). From any desktop browser tab, it opens the web app's Save route and hands it the tab's HTML and Address by `postMessage`. The route accepts only that one message shape, checks it, and opens the Save dialog with the handed page, so the Article is the page as the user sees it, logins included. Images are still fetched through the CGI script.

- [x] A web test: the Save route accepts the bookmarklet's message and ignores any other message or shape
- [ ] Saving a logged-in page from Chrome and Firefox keeps its Article
  (review: the hand-over works in Chrome on a public page; logged-in pages and Firefox need a human)
- [x] `make check` passes
