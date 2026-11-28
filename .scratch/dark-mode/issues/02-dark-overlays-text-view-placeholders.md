# 02: Dark overlays, Text view and placeholders

Spec: .scratch/dark-mode/spec.md
**ADRs:** ADR-0010, ADR-0008

**Blocked by:** 01 (Dark Canvas follows the system appearance)

**Status:** done

**What to build:** On the dark Canvas, everything drawn over or around Elements is legible and matches excalidraw.com's dark theme. That covers the selection frame, transform handles, Point handles, group frames, binding highlight, Box-select rectangle and Erase preview. The Text view shows text in the colour it will have on the Canvas. Image placeholders and the Mac cursors have dark variants.

- [x] Core: with dark mode on, `overlay()` uses Excalidraw's dark selection colour (dark `--color-selection`) and transforms the colours Excalidraw themes with `getThemedColor` (group selection, locked); binding highlight and Box-select follow Excalidraw's dark rendering; exact values taken from the excalidraw source and pinned in Rust tests
- [x] Core: with dark mode on, `text_editor()` reports the transformed text colour; the committed text keeps its original colour in the Scene (Rust test)
- [x] The Erase preview shows faded Elements in their dark colours
- [x] Image placeholders use Excalidraw's dark placeholder colours (e.g. `#2E2E2E`) in dark mode (`CanvasRendererTests`)
- [x] Mac cursors stay visible on the dark Canvas
- [x] Switching appearance while the Text view is open updates its text colour without committing or losing the edit
- [x] `make check` passes (`make test` too); NOT yet checked by eye with `make screenshot` in dark mode (needs the system appearance switched)

**Notes:** The Mac cursors needed no change: the custom ones have contrasting outlines (black on white, white on black) and the rest are system cursors, so they are visible on both Canvases. The overlay and Text view refresh on appearance change in `CanvasMetalView.applyAppearance`.
