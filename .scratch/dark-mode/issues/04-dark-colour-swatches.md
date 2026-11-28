# 04: Colour swatches show their dark colour

Spec: .scratch/dark-mode/spec.md
**ADRs:** ADR-0010, ADR-0008

**Blocked by:** 01 (Dark Canvas follows the system appearance), for the core transform via UniFFI

**Status:** done

**What to build:** In dark mode, the swatches of the colour picker and the Properties panel show each colour as it will look on the dark Canvas (as Excalidraw does), so picking "black" gives no surprise. What is chosen, stored, typed and spoken stays the Drawing's own colour.

- [x] Swatches (palette, shades, top picks, current colour) display the core's transformed colour in dark mode, and the plain colour in light mode
- [x] Hex input and the stored value stay the untransformed colour
- [x] A Selection with mixed colours still shows none chosen in dark mode
- [x] VoiceOver colour names stay those of the untransformed colours
- [x] Covered by `ColorPaletteTests` / `PropertiesPanelTests`
