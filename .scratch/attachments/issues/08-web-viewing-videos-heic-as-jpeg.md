# 08: Web: viewing Videos, HEIC as JPEG

Spec: .scratch/attachments/spec.md
**ADRs:** ADR-0044, ADR-0029, ADR-0014

**What to build:** In the web app a Video in a Description or Body plays with the browser's own controls (`<video controls preload="metadata">` from a blob URL). A HEIC picture pasted or dropped is stored as JPEG when the browser can decode it, and refused otherwise.

**Blocked by:** 03

**Status:** ready-for-agent

- [ ] Video blocks show as `<video>` in Tasks and Notes; a missing file shows a placeholder
- [ ] Blob URLs are made once per reference and released on dispose
- [ ] HEIC converts to JPEG through the canvas or is refused; other non-web pictures still become PNG
- [ ] Covered in browser tests with fake files
