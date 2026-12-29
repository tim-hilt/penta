# 07: Texts in their Font on the web Canvas

Spec: .scratch/fonts/spec.md
**ADRs:** ADR-0048, ADR-0008, ADR-0014

**Blocked by:** 02, 03, 05

**Status:** ready-for-agent

**What to build:** In the web app, a Drawing's Normal texts are shown in Inter, the font of the UI, and its Code texts in Hack: on the Canvas, in the Text view, in thumbnails and in Image Files.

The Excalifont class becomes one for any typeface, as on Apple. The outline reader takes Inter's default instance, Regular.

- [ ] Normal and Code texts and Labels are measured and drawn in their typeface, with kerning, sharp at every zoom
- [ ] The outline reader reads the Inter and Hack files, tested against numbers read from them
- [ ] The Text view turns off the font features the outline reader doesn't apply, and its widths agree with the Canvas in every Font
- [ ] Characters a typeface lacks show the placeholder box, as with Excalifont
- [ ] Thumbnails and Image Files show the Fonts
- [ ] Hand-drawn texts are drawn as before
- [ ] Each font file is downloaded once for both the UI and the Canvas
