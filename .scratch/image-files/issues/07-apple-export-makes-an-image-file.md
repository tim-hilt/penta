# 07: Apple: Export makes an Image File

Spec: .scratch/image-files/spec.md
**ADRs:** ADR-0041, ADR-0010, ADR-0007

**What to build:** On Mac, iPad and iPhone, the Export sheet saves an Image File: the white 2x picture of the Selection (or of the Scene) with that Drawing embedded, named `<Drawing>.excalidraw.png`. Copy to Clipboard copies the same bytes. This brings in the Swift Image File module that later tickets use (the Compression framework's zlib, a fakeable painter), the counterpart of the web one.

**Blocked by:** 01

**Status:** in-review

- [x] Save PNG… in the Export sheet suggests `<Drawing>.excalidraw.png` and writes the Image File
- [x] The embedded Drawing is the Selection's when there is one, else the whole Scene
- [x] Copy to Clipboard puts the same bytes on the pasteboard as PNG
- [x] The module reads `.excalidraw` JSON, an Image File and any PNG with a Drawing; other bytes report "not a Drawing"
- [x] Swift tests cover the module and `ExportedImage` (prior art: `PNGExportTests`)
