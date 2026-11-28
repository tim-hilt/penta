# 02: Description Live Preview on Apple

Spec: .scratch/markdown/spec.md
**ADRs:** ADR-0001, ADR-0028

**Status:** done

**Blocked by:** 01

**What to build:** **parse a Description** (headings, Inline formatting, `- ` and `N. ` lists, links, fenced code blocks, quotes; Images are parsed but drawn in 08) and **the raw range for a caret** in the core. A shared `MarkdownEditor` (TextKit 2 `UITextView`/`NSTextView`) replaces `DescriptionField` in the New Task, New Subtask and edit sheets. It renders every line but the raw range, opens links on tap or click, pastes rich text as plain text, grows with its content, and follows Dark mode.

- [x] Core: parse a Description with block and inline spans and marker ranges, and rendered list numbers counting from the first. Tested per kind, plus literal fallbacks and UTF-16
- [x] Core: the raw range is the caret's line, or the whole fence (tested)
- [x] Bindings expose both
- [x] `MarkdownEditor` in all three sheets, with the sheet scrolling; VoiceOver announces headings and links
- [x] Model test: the sheet saves the Description text unchanged
- [x] Checked with `make screenshot SCREEN=task` on mac, ipad and iphone, light and Dark
- [x] `make check` passes
