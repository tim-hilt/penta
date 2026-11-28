# 03: Dimensions while drawing shapes and for several Elements

Spec: .scratch/dimensions/spec.md
**ADRs:** ADR-0006

**Blocked by:** 01

**Status:** done

**What to build:** Dimensions also show while a shape is drawn by dragging (rectangle, diamond, ellipse, from zero size). When several Elements or a Group are resized together, Dimensions show one width and height for the Selection's transform box, not one pair per Element. Moving, rotating and tapping never show Dimensions.

- [x] Core: drawing a shape by dragging, with the setting on, gives width and height Dimensions that follow the pointer
- [x] Core: resizing a Selection of several Elements or a Group gives one pair for the Selection's transform box
- [x] Core: moving, rotating and tapping give no Dimensions
- [x] Rust tests through the Editor's public API with pointer sequences
- [x] Checked by eye on one device (web, with Playwright)
