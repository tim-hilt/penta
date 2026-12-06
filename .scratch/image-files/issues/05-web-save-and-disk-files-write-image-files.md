# 05: Web: Save As…, Save a Copy… and Disk Files write Image Files

Spec: .scratch/image-files/spec.md
**ADRs:** ADR-0041, ADR-0040, ADR-0010

**What to build:** In the web app, Save As… writes the whole Drawing as an Image File and ties it; Save a Copy… writes (Chromium) or downloads (Safari, Firefox) one. A Disk File named `.png` gets a new picture whenever its Scene changes, also after an outside edit was merged; a `.excalidraw` Disk File stays JSON.

**Blocked by:** 04

**Status:** ready-for-agent

- [ ] Save As… and Save a Copy… suggest `<Drawing>.excalidraw.png` and write the whole Drawing, Selection or not
- [ ] Safari and Firefox download `<Drawing>.excalidraw.png`
- [ ] An autosave with a Scene change writes a new Image File to a `.png` Disk File; one without writes nothing
- [ ] A merge of outside edits writes the result back as an Image File with a new picture
- [ ] A Disk File whose picture differs but whose Drawing is the same is not rewritten (pixels never take part in comparing)
- [ ] A `.excalidraw` Disk File keeps being written as JSON, never renamed
- [ ] An empty Drawing writes a small blank white picture
- [ ] Vitest over the existing `DiskFiles`, `DrawingExport` and `Gallery` fakes covers each case
