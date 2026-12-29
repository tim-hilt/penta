# 01: Code in Hack on Apple

Spec: .scratch/fonts/spec.md
**ADRs:** ADR-0028

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

**What to build:** On the Mac, iPad and iPhone, code is set in Hack wherever the app shows it: Notes, Task Descriptions, Articles, Titles and previews, and the Quick Add field. Its lowercase letters are as tall as those of the text around it, and it looks bold in bold text or a heading and slanted in italic text.

Hack Regular 3.003 is bundled unchanged with its licence. One function gives the code font for a text font, and both the Markdown styler and the Title formatting use it.

- [ ] Hack Regular and its licence are in the app; no other style of it is
- [ ] The Excalifont document becomes one on all bundled fonts, saying where each file comes from
- [ ] Inline code and fenced code are in Hack in Notes, Descriptions and Articles; code in Titles, previews and Quick Add too
- [ ] The size is worked out from the x-heights of the two fonts, not a constant; a test compares the x-heights
- [ ] Code follows Dynamic Type as the text around it does
- [ ] Bold, italic and bold italic code are synthesised and tell apart from regular code
- [ ] Characters Hack lacks still show, from the system's fonts
- [ ] Counters and percentages keep the system font
- [ ] Tests in the Markdown styler and Title formatting suites
- [ ] Checked by eye with `make screenshot`
