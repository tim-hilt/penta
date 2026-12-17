# 06: Paste an address over a selection on one line

Spec: .scratch/web-links/spec.md
**ADRs:** ADR-0028

**Status:** ready-for-agent

**Blocked by:** 04

**What to build:** Pasting an address over selected text on one line turns it into `[text](address)` in Task and Note Titles, Quick Add, Descriptions and Note Bodies, on Apple and on the web. Only when the clipboard, trimmed, is exactly one `http(s)://` address; otherwise, and with nothing selected, it's an ordinary paste. One Undo restores the selected text; Paste and Match Style wraps too; the caret ends after the link.

- [ ] Core (TDD): a paste function next to `toggle_inline`/`return_at` takes text, selection and pasted string, returns a `TextEdit` or nothing. Nothing when: clipboard isn't one address, selection empty, in code, on an Image/Video line, overlapping a link, or the result isn't exactly one link (`]` in the text, space or unbalanced `)` in the address)
- [ ] Bindings to Swift and web
- [ ] Apple: Title fields and Live Preview editor apply the edit as one undoable change, for Paste and Paste and Match Style. Tested
- [ ] Web: Title and Description fields apply it on `paste`. Tested in the field browser tests
