# 04: Web: Open… and Import… read Image Files

Spec: .scratch/image-files/spec.md
**ADRs:** ADR-0041, ADR-0040

**What to build:** In the web app, Open… and Import… take Image Files and excalidraw.com's embedded-scene PNGs as well as `.excalidraw` files. An Opened Image File is tied as the Drawing's Disk File, and edits made to it elsewhere are merged in, as for `.excalidraw` Disk Files.

**Blocked by:** 03

**Status:** ready-for-agent

- [ ] Pickers filter on `image/png` (`.png`) and the existing `.excalidraw` type, never on `.excalidraw.png`
- [ ] A Drawing made from `arch.excalidraw.png`, `arch.png` or `arch.excalidraw` is named "arch" (the next free name if taken)
- [ ] A PNG with no Drawing is refused with "*photo.png* has no Drawing in it"; nothing is made
- [ ] Opening an Image File that is already a Drawing's Disk File opens that Drawing
- [ ] An outside edit to a tied Image File is read through the Image File module and merged per Element on open and on returning to the tab
- [ ] Vitest over the existing fakes in `DiskFiles` and `Gallery` tests covers each case
