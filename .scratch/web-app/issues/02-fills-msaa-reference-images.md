# 02: Fills, 4× MSAA and renderer reference-image tests

Spec: .scratch/web-app/spec.md
**ADRs:** ADR-0002, ADR-0008, ADR-0015

**Blocked by:** 01

**Status:** done

**What to build:** The sample Drawing shows its fills (solid, hachure, cross-hatch) and filled arrowheads as on the native app, drawn with stencil-then-cover and 4× MSAA. The renderer gets reference-image tests in the browser like the Swift `CanvasReferenceTests`, so every later rendering change is checked against pictures.

- [x] TS port of the Swift `FillMesh` (fan triangles plus cover, nonzero and even-odd as the core says), with its Swift tests ported to Vitest on Node
- [x] Stencil-then-cover fill pipeline in WGSL with 4× MSAA, ported from the Metal renderer
- [x] An offscreen render path using the production Canvas renderer (port of `OffscreenFrame`/`OffscreenRender`)
- [x] Vitest browser mode with Playwright's Chromium and WebGPU, run by its own make target, outside `make check`
- [x] Image comparison with the Swift tolerance (8/255 per channel, 0.02 % of pixels), references kept in the web app's folder, missing references recorded, failures writing expected/actual/diff images
- [x] Reference tests for strokes, dashes and every fill style, ported from `CanvasReferenceTests` and `FillRenderingTests`
- [x] How to record and review references is documented, like `docs/renderer-reference-images.md`
