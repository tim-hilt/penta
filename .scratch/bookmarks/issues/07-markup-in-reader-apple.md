# 07: Markup in the Reader on Apple

Spec: .scratch/bookmarks/spec.md
**ADRs:** Bookmarks ADR-0002, Books ADR-0006

**Status:** done

**Blocked by:** 01, 03

**What to build:** In the Reader, selecting text offers Highlight in the Default Highlight Color. Highlights may span paragraphs and can be recolored or deleted. A Highlight can have a Comment, and a Comment can also be put on a spot. The palette is the one shared with Books (01). Anchors are UTF-16 start and end offsets into the stored Markdown, with the quoted text as fallback. Highlights are drawn as background ranges over the styled text. Reuse the Books Highlight popover, Highlight Color grid and Comment editor. Markup lives in the Bookmark's state file. Drop Article and Delete take it.

- [x] Store tests: add, recolor and delete Highlights; write and delete Comments on Highlights and spots; round-trip; Drop Article clears Markup
- [x] A Custom Color added in Books is offered in Bookmarks
- [x] Checked by eye on mac, ipad and iphone in light and Dark mode
- [x] `make check` passes
