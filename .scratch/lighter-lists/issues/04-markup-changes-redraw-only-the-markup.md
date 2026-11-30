# 04: Changing Markup redraws only the Markup

Spec: .scratch/lighter-lists/spec.md
**ADRs:** ADR-0028, ADR-0034, Bookmarks ADR-0002

**What to build:** In the Reader, adding, recolouring or removing a Highlight or Comment shows at once, even in a long Article. The scroll position stays. The Article's Markdown styling and links are applied only when the Article Text changes. Clearing old Markup gives back what was underneath, such as a code block's tint. The spec gives the mechanism: TextKit 2 rendering attributes if Markup taps and the system find bar keep working; otherwise resetting only the old Markup's ranges.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] `ArticleTextViewTests`: adding then removing a Highlight over a code block leaves the text looking as before, the tint included
- [ ] `ArticleTextViewTests`: on the generated long Article, a Markup change completes within a budget that a full restyle exceeds (measure both first; record the numbers under `## Comments`)
- [ ] Comments gain their dotted underline when added and lose it when removed
- [ ] A tap on a Highlight far down still lands on it; the find bar test still passes
- [ ] `make check` passes
