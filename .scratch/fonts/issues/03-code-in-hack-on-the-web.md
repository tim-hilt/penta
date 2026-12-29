# 03: Code in Hack on the web

Spec: .scratch/fonts/spec.md
**ADRs:** ADR-0028

**Blocked by:** 01, 02

**Status:** in-review

**What to build:** In the web app, code is set in Hack wherever it is shown: Notes, Descriptions, Articles, Titles and previews, and Quick Add. It has the size of the text around it, as Hack and Inter have the same x-height.

- [x] The two code rules become one, naming Hack with the browser's monospaced font as the fallback
- [x] The 90 % size rule is gone; inline and fenced code have the size of their text
- [x] Bold and italic code look bold and slanted, synthesised by the browser
- [x] The web build, the Docker image and the offline precache include Hack
- [x] Browser tests check the font and size of inline code, fenced code and code in a Title
