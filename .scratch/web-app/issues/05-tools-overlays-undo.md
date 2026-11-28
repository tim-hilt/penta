# 05: Tools, overlays and undo

Spec: .scratch/web-app/spec.md
**ADRs:** ADR-0006, ADR-0008

**Blocked by:** 04

**Status:** done

**What to build:** A desktop toolbar offers every Tool of the native app and the Tool lock; with them the user draws rectangles, diamonds, ellipses, lines, arrows and freedraw Strokes, erases, and selects, moves, resizes and turns Elements, edits Point handles, Box-selects, and binds arrows. Selection frames, transform handles, Point handles, group frames, binding highlights, the Box-select rectangle, erase previews and the laser show as on the native app. Undo and redo buttons work.

- [x] Desktop toolbar ported from the native app's, with accessible labels and keyboard focus
- [x] Overlay drawing ported from the Swift renderer (core's overlay description), with reference images
- [x] Freedraw Strokes grow while drawn; pen pressure kept, simulated pressure for finger and mouse (in the core)
- [x] Undo and redo controls as in the native app
- [x] Reference images for the overlays, ported where Swift has them
