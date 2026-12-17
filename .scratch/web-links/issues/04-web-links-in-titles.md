# 04: Web Links in Task and Note Titles

Spec: .scratch/web-links/spec.md
**ADRs:** ADR-0028

**Status:** ready-for-agent

**Blocked by:** 02

**What to build:** Task and Note Titles take Web Links, as `[text](url)` and bare, on Apple and on the web. Unfocused, a Title shows a Markdown link as its text, underlined; a focused Title field (Quick Add, Task sheet, Note) shows it as typed, not clickable. In a Task row, tapping a Title's Web Link opens the page (in-app sheet on Apple, new tab on web) and does not open the Task; a tap elsewhere opens the Task. The Description preview and the parent-Title marker stay plain.

- [ ] Core (TDD): the Title parse returns Inline formatting and links (both forms, same bare rule); bindings to Swift and web updated
- [ ] Apple Title formatting: link text colour + underline + link; markers removed or hidden as for Inline formatting. Tested in the Title formatting tests
- [ ] Web Title renderer emits anchors; row click on an anchor opens the link only. Tested in the Title text tests
- [ ] UI test, Apple: tap a Web Link in a Task row's Title shows the page sheet, not the Task
- [ ] Browser test, web: clicking a row Title's Web Link opens a new tab, not the Task
- [ ] Quick Add Shortcuts never fire inside a link's address
