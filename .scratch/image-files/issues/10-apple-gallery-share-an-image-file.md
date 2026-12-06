# 10: Apple: the Gallery card shares an Image File

Spec: .scratch/image-files/spec.md
**ADRs:** ADR-0041

**What to build:** The share in a Gallery card's context menu shares `<Drawing>.excalidraw.png` instead of the `.excalidraw` file, drawn without opening the Drawing, so that it previews as a picture.

**Blocked by:** 07

**Status:** ready-for-agent

- [ ] The card's share hands on an Image File of the whole Drawing named `<Drawing>.excalidraw.png`
- [ ] The picture is drawn through the path thumbnails use (loading, decoding and encoding off the main thread), without opening the Drawing
- [ ] A Swift test checks the shared bytes decode to the Drawing
