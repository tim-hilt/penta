# 09: Apple: Save As…, Save a Copy… and Disk Files write Image Files

Spec: .scratch/image-files/spec.md
**ADRs:** ADR-0041, ADR-0040, ADR-0010

**What to build:** On Apple, Save As… writes the whole Drawing as an Image File and ties it; Save a Copy… writes one. A Disk File named `.png` gets a new picture whenever its Scene changes, also after a merge; a `.excalidraw` Disk File stays JSON.

**Blocked by:** 08

**Status:** ready-for-agent

- [ ] Save As… (⇧⌘S) and Save a Copy… (⌘S) suggest `<Drawing>.excalidraw.png` and write the whole Drawing
- [ ] An autosave with a Scene change writes a new Image File to a `.png` Disk File; one without writes nothing
- [ ] A merge of outside edits writes the result back with a new picture
- [ ] A Disk File whose picture differs but whose Drawing is the same is not rewritten
- [ ] A `.excalidraw` Disk File keeps being written as JSON, never renamed
- [ ] An empty Drawing writes a small blank white picture
- [ ] Swift tests over temporary folders cover each case
