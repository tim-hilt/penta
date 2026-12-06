# 08: Apple: Open… and Import… read Image Files

Spec: .scratch/image-files/spec.md
**ADRs:** ADR-0041, ADR-0040

**What to build:** On Apple, Open… and Import… take Image Files and excalidraw.com's embedded-scene PNGs as well as `.excalidraw` files, also from Finder's Open With and from Files' Open in pkm. An Opened Image File is tied as the Drawing's Disk File and outside edits to it are merged in.

**Blocked by:** 07

**Status:** in-review

- [x] The apps declare `public.png` as a document type with the Editor role and Alternate rank beside `.excalidraw`; pkm never becomes the default for PNGs
- [x] Open/Import pickers allow PNG and `.excalidraw`
- [x] Names drop `.excalidraw.png`, `.png` or `.excalidraw`; the next free name if taken
- [x] A PNG with no Drawing is refused with "*photo.png* has no Drawing in it"
- [x] Opening an Image File that is already a Drawing's Disk File opens that Drawing
- [x] Outside edits to a tied Image File are merged per Element on open and on coming to the front
- [x] Swift tests over temporary folders cover each case (prior art: `DrawingStoreTests`, `DroppedFilesTests`)
