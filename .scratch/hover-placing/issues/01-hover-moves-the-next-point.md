# A hovering pointer moves the next point of a line being placed

Status: resolved
**ADRs:** ADR-0006

After a tap starts a line or arrow, `draw_linear` lets a hovering pointer show the next point (and, for an arrow, highlight the shape its end would bind to). The core does this for a `Move` of a pointer that is not down, but no client sends those: hovers reach only `Editor::hover`, which highlights the start shape of the arrow Tool.

Fix: `Editor::hover` also follows the line being placed (it needs the modifiers for shift snapping), as on excalidraw.com.

## Comments

Fixed: `Editor::hover` takes `Modifiers` and moves the next point of a line being placed; Mac, iOS and web clients pass the modifiers and sync the Scene on hover.
