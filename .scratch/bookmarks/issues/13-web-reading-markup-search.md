# 13: Web Reading Progress, Markup, Immersive Mode and Search

Spec: .scratch/bookmarks/spec.md
**ADRs:** Bookmarks ADR-0002, Books ADR-0006

**Status:** done

**Blocked by:** 06, 07, 08, 12

**What to build:** The web Reader gets what 06, 07 and 08 gave Apple:
- Reading Progress (reopening where left off, moving back) and Last Read, with progress shown in rows and Details
- Immersive Mode
- Highlights across paragraphs in the shared palette, recolor and delete, Comments on Highlights and spots
- Search in the list's toolbar, and Article Search in the Reader with Jumps between matches

All through the same store interface.

- [x] Browser tests for selecting text into a Highlight and for Article Search Jumps
- [x] Checked by eye on web at desktop and phone widths, light and Dark mode
- [x] `make check` passes
