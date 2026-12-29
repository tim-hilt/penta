# 06: Texts in their Font on the Apple Canvas

Spec: .scratch/fonts/spec.md
**ADRs:** ADR-0048, ADR-0008, ADR-0010

**Blocked by:** 01, 05

**Status:** ready-for-agent

**What to build:** On the Mac, iPad and iPhone, a Drawing whose texts carry another font, such as one from excalidraw.com, shows them in the nearest Font: Normal in San Francisco, Code in Hack. That holds on the Canvas, in the Text view, in thumbnails and in Image Files.

The Excalifont class becomes one for any typeface with its own glyph cache. One object picks the typeface by Font and is the measurer. San Francisco is laid out at one fixed optical size and tracking, that of body text, and scaled.

- [ ] Normal and Code texts and Labels are measured and drawn in their typeface, sharp at every zoom
- [ ] Widths grow linearly with the font size in every Font
- [ ] The Text view has the font, line height and width of the Canvas in every Font at several zooms, so nothing jumps on commit
- [ ] Characters a typeface lacks come from the system's fonts
- [ ] Thumbnails and Image Files show the Fonts
- [ ] Hand-drawn texts are drawn as before: their reference pictures don't change
- [ ] A new reference picture has all three Fonts; the one with a text in another family is updated on purpose
- [ ] Tests of advances and outlines against numbers read from the font files, as those of Excalifont
