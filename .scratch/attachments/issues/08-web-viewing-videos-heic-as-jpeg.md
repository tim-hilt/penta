# 08: Web: viewing Videos, HEIC as JPEG

Spec: .scratch/attachments/spec.md
**ADRs:** ADR-0044, ADR-0029, ADR-0014

**What to build:** In the web app a Video in a Description or Body plays with the browser's own controls (`<video controls preload="metadata">` from a blob URL). A HEIC picture pasted or dropped is stored as JPEG when the browser can decode it, and refused otherwise.

**Blocked by:** 03

**Status:** in-review

- [x] Video blocks show as `<video>` in Tasks and Notes; a missing file shows a placeholder
- [x] Blob URLs are made once per reference and released on dispose
- [x] HEIC converts to JPEG through the canvas or is refused; other non-web pictures still become PNG
- [x] Covered in browser tests with fake files
