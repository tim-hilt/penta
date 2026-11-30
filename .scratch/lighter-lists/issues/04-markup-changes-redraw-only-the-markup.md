# 04: Changing Markup redraws only the Markup

Spec: .scratch/lighter-lists/spec.md
**ADRs:** ADR-0028, ADR-0034, Bookmarks ADR-0002

**What to build:** In the Reader, adding, recolouring or removing a Highlight or Comment shows at once, even in a long Article. The scroll position stays. The Article's Markdown styling and links are applied only when the Article Text changes. Clearing old Markup gives back what was underneath, such as a code block's tint. The spec gives the mechanism: TextKit 2 rendering attributes if Markup taps and the system find bar keep working; otherwise resetting only the old Markup's ranges.

**Blocked by:** None (can start immediately)

**Status:** done

- [x] `ArticleTextViewTests`: adding then removing a Highlight over a code block leaves the text looking as before, the tint included
- [x] `ArticleTextViewTests`: on the generated long Article, a Markup change completes within a budget that a full restyle exceeds (measure both first; record the numbers under `## Comments`)
- [x] Comments gain their dotted underline when added and lose it when removed
- [x] A tap on a Highlight far down still lands on it; the find bar test still passes
- [x] `make check` passes

## Comments

Mechanism: TextKit 2 rendering attributes (`ArticleBody.update`); the text storage keeps only the Markdown styling and links, set when the Article changes. Taps use `ArticleLayout` offsets, so they are unaffected.

Long Article (4000 paragraphs), a Markup change vs. a full restyle (`MarkdownStyler.style`, links not counted): macOS 0.03 ms vs 34 ms; iOS simulator 0.09 ms vs 75 ms. The test requires under a tenth of the restyle.

Review: a Markup change removes the Markup's rendering attributes over the whole document, then draws the new Markup (no per-range clearing). Rendering attributes survive re-layout (checked by pixels on macOS after a width change). New test: another Article shows none of the former one's Markup.
