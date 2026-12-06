# 03: Web: Export makes an Image File

Spec: .scratch/image-files/spec.md
**ADRs:** ADR-0041, ADR-0010, ADR-0014

**What to build:** The web app's Export gives an Image File: the white 2x picture of the Selection (or of the Scene, with nothing selected) with that Drawing embedded, downloaded as `<Drawing>.excalidraw.png`. Copy to Clipboard copies the same bytes. This brings in the web Image File module that later tickets use: Drawing bytes and a scope in, Image File bytes out (drawing through a fakeable painter, deflating with `CompressionStream`), and file bytes in, Drawing bytes or "not a Drawing" out.

**Blocked by:** 01

**Status:** ready-for-agent

- [ ] Export downloads `<Drawing>.excalidraw.png`; the picture is as today (light, 2x, white)
- [ ] The embedded Drawing is the Selection's (with its Labels and files) when there is one, else the whole Scene
- [ ] Copy to Clipboard puts the same bytes on the clipboard as `image/png`
- [ ] The module reads `.excalidraw` JSON, an Image File and any PNG with a Drawing; other bytes report "not a Drawing"
- [ ] Vitest covers the module (fake painter, real `CompressionStream`) and `DrawingExport`; a browser test decodes the Drawing out of a real export
