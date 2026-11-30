# 03: Themed text surfaces and neutrals (web)

Spec: ../spec.md
**ADRs:** ADR-0038

**Status:** ready-for-agent

**Blocked by:** 01

**What to build:** Task Description, Note Body and Article text, markers, quotes and code fences follow the Theme (text, secondary step, control-fill step). Translucent grey borders and fills on themed surfaces move to derived steps; shadows stay black. Drawings, Book pages and semantic colours (destructive, priority, Tag, Highlight) are unchanged.

- [ ] Description, Note Body and Article use the Theme's colours in every Theme
- [ ] No grey seams on themed surfaces
- [ ] Drawings, exports, Book pages and Highlight Colors unchanged
- [ ] Contrast test also covers the destructive red against every Theme background, failures reported
