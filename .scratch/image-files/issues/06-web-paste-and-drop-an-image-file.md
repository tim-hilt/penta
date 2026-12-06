# 06: Web: paste and drop an Image File

Spec: .scratch/image-files/spec.md
**ADRs:** ADR-0041

**What to build:** In the web app, pasting or dropping a PNG that holds a Drawing onto the Canvas adds its Elements at that point; any other PNG is still inserted as a picture.

**Blocked by:** 02, 04

**Status:** ready-for-agent

- [ ] A pasted Image File adds its Elements around the pointer (or the view's middle), selected, as one undo step
- [ ] A dropped Image File adds its Elements at the drop point
- [ ] excalidraw.com's embedded-scene PNG does the same
- [ ] A PNG without a Drawing is inserted as a picture, as today
- [ ] Vitest covers the image input deciding between Elements and a picture
