# 09: Pick a text's Font on the web

Spec: .scratch/fonts/spec.md
**ADRs:** ADR-0048, ADR-0014

**Blocked by:** 07, 08

**Status:** ready-for-agent

**What to build:** In the web app, the Properties panel has the same "Font" row as on Apple, and the phone layout has it in the `Tт` popover. It uses the core's property from ticket 08.

- [ ] The web bindings carry the Font property and the shown Font
- [ ] The row sits above "Font size", with the same names, icons and behaviour as on Apple
- [ ] It changes the Selection, Labels, the text being edited and the next text
- [ ] It shows none chosen for a mixed Selection
- [ ] The buttons have accessible names
- [ ] Property group tests, as those of the font size
- [ ] Checked by eye at desktop and phone widths
