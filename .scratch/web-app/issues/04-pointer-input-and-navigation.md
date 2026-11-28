# 04: Pointer input and navigation

Spec: .scratch/web-app/spec.md
**ADRs:** ADR-0006, ADR-0007

**Blocked by:** 02

**Status:** done

**What to build:** On the open Drawing the user can pan with the Hand Tool, two fingers or the trackpad/wheel, pinch to zoom the Canvas (never the page), and use the zoom controls (zoom out, reset, zoom in) and zoom to fit. Every pointer goes to the core as on Swift, so taps, drags and gestures behave exactly like the native app. The browser never interferes: no page zoom, double-tap zoom, text-selection callout, magnifier or overscroll on the Canvas.

- [x] Pointer Events forwarded to the core with position, pointer kind (finger/pen/mouse from `pointerType`), pressure for pens and timestamp; pointer capture and cancel handled
- [x] Wheel and trackpad scroll/pinch mapped as the Swift Mac client maps them
- [x] Canvas has `touch-action: none` and suppresses page zoom, double-tap zoom, callout, selection and overscroll
- [x] Zoom controls as in the native app's desktop layout; viewport changes do not cross into the core per frame beyond what Swift does (ADR-0007)
- [x] Redraws only when the core's revision or the viewport changed
- [x] Cursor follows the core's cursor (port of `CanvasCursor`'s shapes as CSS cursors)
- [x] Node tests that the event mapping produces the core input Swift produces for the same events
