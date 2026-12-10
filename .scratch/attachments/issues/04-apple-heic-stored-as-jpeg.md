# 04: Apple: HEIC is stored as JPEG

Spec: .scratch/attachments/spec.md
**ADRs:** ADR-0044, ADR-0029

**What to build:** A pasted or dropped HEIC photo is stored as a high-quality JPEG, not PNG. PNG, JPEG, GIF and WebP stay byte for byte; other picture formats (TIFF, SVG…) still become PNG.

**Blocked by:** 01

**Status:** ready-for-agent

- [ ] HEIC becomes JPEG at high quality through ImageIO
- [ ] Web formats are unchanged byte for byte; TIFF still becomes PNG
- [ ] A HEIC fixture is committed; covered in the stored-picture tests
