# 08: Paste, drop and show Images on the web

Spec: .scratch/markdown/spec.md
**ADRs:** ADR-0014, ADR-0029

**Status:** done

**Blocked by:** 03, 07

**What to build:** The same as 07, in the web editor. Images show as `<img>` read from the Tasks folder, and any other format is converted to PNG through a canvas.

- [x] Browser test: pasting a PNG inserts the reference and shows the Image
- [x] Pasting a picture into the Title does nothing
- [x] `make check` passes
