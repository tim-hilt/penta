# 01: Web Links look and open alike in Descriptions, Note Bodies and Articles

Spec: .scratch/web-links/spec.md
**ADRs:** ADR-0028

**Status:** ready-for-agent

**Blocked by:** None (can start immediately)

**What to build:** Existing `[text](url)` Web Links in Descriptions, Note Bodies and the Reader are drawn in the text's own colour with a solid underline, never the accent colour, on Apple and on the web. On Apple, a click or tap in a Description or Note Body opens the page on the in-app page sheet (through the `openURL` environment action, like the Reader), and an Item Link opens its Item. The web keeps opening a new tab. A Comment's dotted underline stays drawn where it covers a Web Link.

- [ ] Apple Live Preview styler: rendered link is text colour + single underline + link attribute; the text view's link-text attributes keep the text colour; plain on the caret line. Tested in the styler tests
- [ ] Apple Reader: links in text colour + single underline; Comment's dotted underline wins where they overlap. Tested in the Reader text-view tests
- [ ] Apple editor opens links via `openURL`, not `UIApplication.open`/`NSWorkspace.open`; `http(s)` lands on the page sheet, `penta://` on the Item
- [ ] macOS: pointing-hand cursor over links in editor and Reader
- [ ] Web: rendered link anchors use `currentColor` + underline + pointer cursor in Descriptions, Note Bodies and the Reader. Tested in the Description field tests
- [ ] VoiceOver reads links as links (Apple)
- [ ] Screenshots on mac and iphone checked by eye
