# 02: The Reader scrolls its text view itself

Spec: .scratch/article-reader-performance/spec.md
**ADRs:** ADR-0028, Bookmarks ADR-0002

**What to build:** A long Article scrolls smoothly and uses little memory, because the Reader lays out and draws only what is on screen and near it. The Reader's text view does its own scrolling (`UITextView`; `NSTextView` in its `NSScrollView` on macOS), replacing the SwiftUI `ScrollView` around a full-height, non-scrolling text view. Everything else works as before:
- Reading Progress is saved when scrolling rests and restored once on open.
- Immersive Mode toggles on a tap.
- Markup popovers open over their text wherever the Article is scrolled.
- Highlight and Comment are offered on a selection.
- The current find bar's Jumps scroll to the match.

The 680 pt reading width and the margin stay. Offset↔point lookups lay out only up to the offset they need, never the whole document. The text is set only when the Article changes (tracked by the coordinator), not by comparing the whole text on every update.

**Blocked by:** None (can start immediately)

**Status:** in-review

- [x] Hosted view test, on a generated long Article (thousands of linked paragraphs), following `ReaderEPUBViewTests`: opening lays out only part of the text
- [x] Same test, with a generous time budget as in `CanvasRendererTests`: opening and restoring Reading Progress near the end stay within it
- [x] Hosted view test: Reading Progress saved after scrolling far down reopens at the same line
- [x] Hosted view test: a tap on a Highlight far down opens its popover over it
- [x] Checked by eye with `make screenshot` on mac, ipad and iphone; the reading width and margins are unchanged (iphone, ipad; the Mac screenshot could not capture a window)
- [x] `make check` passes
