# 03: Text drawn in Excalifont

Spec: .scratch/web-app/spec.md
**ADRs:** ADR-0008, ADR-0014

**Blocked by:** 02

**Status:** done

**What to build:** Texts and Labels in a Drawing show in Excalifont, as filled outlines that stay sharp at any zoom, positioned, wrapped, aligned and turned as on the native app. Characters Excalifont lacks show as the font's missing-glyph box.

- [x] A small TTF reader in TS (cmap, glyf, hmtx, and kerning if Excalifont has it), port of the Swift `Excalifont`: advances for measuring, glyph outlines in the core's verb/coordinate format at the design size, cached per glyph
- [x] The core's TextMeasurer port is an imported JS function backed by that reader, so wrapping and Label sizes match the native app
- [x] TS port of `TextLineOutline`; text drawn through the fill pipeline with the nonzero rule
- [x] The TTF is served as is and loaded before the first frame
- [x] Node tests ported from `ExcalifontTests` against the real TTF; reference images ported from `TextRenderingTests`
