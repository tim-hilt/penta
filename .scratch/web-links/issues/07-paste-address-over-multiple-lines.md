# 07: Paste an address over a selection across lines

Spec: .scratch/web-links/spec.md
**ADRs:** ADR-0028

**Status:** ready-for-agent

**Blocked by:** 06

**What to build:** Pasting an address over a selection spanning lines in a Description or Note Body wraps each line's selected part into its own `[part](address)`, with list, heading and quote markers left outside. Lines that can't be wrapped (empty or whitespace-only part, code, Image/Video line, overlapping a link, not exactly one link) stay unchanged; if none can, it's an ordinary paste. One Undo restores everything.

- [ ] Core (TDD): the paste function handles several lines: markers kept outside, each skip reason, no wrappable line, resulting selection after the last link
- [ ] Apple and web apply the single edit as one undoable change. Tested
