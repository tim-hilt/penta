# 11: Apple: paste and drop an Image File

Spec: .scratch/image-files/spec.md
**ADRs:** ADR-0041

**What to build:** On Apple, pasting or dropping a PNG that holds a Drawing onto the Canvas adds its Elements at that point; any other PNG is still inserted as a picture.

**Blocked by:** 02, 08

**Status:** ready-for-agent

- [ ] A pasted Image File (menu, ⌘V, Context menu) adds its Elements at the point, selected, as one undo step
- [ ] A dropped Image File from Finder or Files adds its Elements at the drop point
- [ ] excalidraw.com's embedded-scene PNG does the same
- [ ] A PNG without a Drawing is inserted as a picture, as today
- [ ] Swift tests cover both (prior art: `DroppedFilesTests`)
