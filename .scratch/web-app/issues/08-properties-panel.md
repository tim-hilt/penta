# 08: Properties panel (desktop layout)

Spec: .scratch/web-app/spec.md
**ADRs:** ADR-0006

**Blocked by:** 05

**Status:** done

**What to build:** On a wide window, the Properties panel beside the Canvas sets stroke colour, background colour, fill style, stroke width, stroke style, sloppiness, edges and opacity (and font size and text alignment for text) on the Selection, or as the style of the next Element with an empty Selection, showing the Selection's values or none chosen where they are mixed, as on the native app.

- [x] Panel and colour picker ported from the Swift `PropertiesPanel`, `PropertyGroups`, `ColorPalette`, `ColorPickerView`, with accessible labels
- [x] Placement from the layout rules ported from `DrawingLayout` (margins, width, top, max height)
- [x] Node tests ported from `PropertiesPanelTests`, `ColorPaletteTests`, `DrawingLayoutTests`
