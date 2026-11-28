# 04: Custom popover, with the Tool family pickers on it

Spec: .scratch/phone-properties/spec.md
**ADRs:** ADR-0013

**Blocked by:** None (can start immediately)

**Status:** done

**What to build:** The app's own popover (ADR-0013), first used by the phone toolbar's Tool family pickers (Rectangle/Diamond/Ellipse, Arrow/Line). It looks like excalidraw.com's: island, radius 8, padding 12, Excalidraw's shadow, a pointer tip toward its anchor, as wide as its content, centred on the anchor but at least 8 pt from the container's edges, its bottom 12 pt above the bar it belongs to, capped to the height above that bar (minus 8 pt) and scrolling beyond it, fading in and out. While it is open, any touch on the Canvas (tap, drag, pinch) only closes it and never reaches the Canvas. VoiceOver treats it as a modal and its escape gesture closes it.

- [x] Pure `DrawingLayout` geometry: popover origin, pointer-tip x and max height from anchor frame, content size, container size and the bar's top
- [x] Geometry tests: centred on the anchor; clamped 8 pt at the left and right edges with the tip still on the anchor; max height in iPhone portrait (393×852) and landscape (852×393)
- [x] A Canvas touch while a popover is open closes it and leaves the Selection, Tool and viewport unchanged
- [x] VoiceOver: focus moves into the popover on open, only its content is reachable, escape closes it
- [x] The Tool family pickers use it; choosing a Tool closes it; behaviour otherwise as before
- [x] Dark mode uses the dark island colours
- [x] Checked by eye with `make screenshot DEVICE=iphone` (portrait) with a family picker open
