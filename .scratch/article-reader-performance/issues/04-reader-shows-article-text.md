# 04: The Reader shows links as their text (Article Text)

Spec: .scratch/article-reader-performance/spec.md
**ADRs:** ADR-0001, ADR-0028, ADR-0034, Bookmarks ADR-0001, Bookmarks ADR-0002

**What to build:** The Reader shows the **Article Text**: the Article with each link `[text](address)` reduced to its text. Links still open in the browser when tapped. Link addresses are no longer laid out, hidden or found by Article Search.

A pure core function gives the Article Text, its links as ranges with their addresses, and conversions both ways between Article Text offsets and Article offsets (UTF-16). It is exposed through the bindings as an object. An Article offset inside a removed address maps to where it was. Images, headings, lists, emphasis, code and quotes stay Markdown and are styled as before, and links get their link attribute from the core's ranges.

The store, Markup, Reading Progress and Sync stay in Article offsets. The Reader converts at its edge, and a Highlight's quoted text comes from the Article. Add **Article Text** to the Bookmarks glossary.

**Blocked by:** 02 (The Reader scrolls its text view itself), since both rework the Reader's text view

**Status:** ready-for-human

- [x] Core tests for Article Text:
  - links, with nested inline formatting in link text
  - images left alone; text without links unchanged
  - conversion both ways with emoji; offsets inside a removed address
- [x] Core test: a Highlight made in Article Text offsets round-trips through the store to the same Article Text range
- [x] `BookmarksModelTests`: Highlights, Comments and Reading Progress set from the Reader land at the right Article offsets, and a Highlight's quoted text is the Article's
- [x] Existing Markup, including a Highlight that ends inside a link's address, shows at the right text
- [x] Article Search no longer finds text in link addresses (with 03: the system find bar's count)
- [x] Bookmarks glossary has **Article Text**
- [ ] The Zephyr 4.5.0 release notes Saved on an iPhone scroll and search smoothly; checked by eye on mac, ipad and iphone (not done: no Bookmarks screen in `make screenshot`, no Zephyr page here)
- [x] `make check` passes

## Comments

Review: code complete. Left for a human: the Zephyr 4.5.0 release notes Saved on an iPhone, and by eye on mac, ipad and iphone.
