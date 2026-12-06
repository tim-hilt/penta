# 08: Apple: Open… and Import… read Image Files

Spec: .scratch/image-files/spec.md
**ADRs:** ADR-0041, ADR-0040

**What to build:** On Apple, Open… and Import… take Image Files and excalidraw.com's embedded-scene PNGs as well as `.excalidraw` files, also from Finder's Open With and from Files' Open in pkm. An Opened Image File is tied as the Drawing's Disk File and outside edits to it are merged in.

**Blocked by:** 07

**Status:** ready-for-agent

- [ ] The apps declare `public.png` as a document type with the Editor role and Alternate rank beside `.excalidraw`; pkm never becomes the default for PNGs
- [ ] Open/Import pickers allow PNG and `.excalidraw`
- [ ] Names drop `.excalidraw.png`, `.png` or `.excalidraw`; the next free name if taken
- [ ] A PNG with no Drawing is refused with "*photo.png* has no Drawing in it"
- [ ] Opening an Image File that is already a Drawing's Disk File opens that Drawing
- [ ] Outside edits to a tied Image File are merged per Element on open and on coming to the front
- [ ] Swift tests over temporary folders cover each case (prior art: `DrawingStoreTests`, `DroppedFilesTests`)
