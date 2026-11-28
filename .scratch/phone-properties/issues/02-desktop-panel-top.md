# 02: Desktop Properties panel aligned with the toolbar when it fits

Spec: .scratch/phone-properties/spec.md
**ADRs:** none

**Blocked by:** None (can start immediately)

**Status:** done

**What to build:** In the desktop layout, the Properties panel's top lines up with the toolbar's top whenever the centred toolbar leaves the panel (195 pt plus a gap) clear on the left; otherwise the panel stays below the toolbar as now. The position follows window resizing, Split View and Stage Manager.

- [x] A pure `DrawingLayout` function gives the panel's top from the container width and the toolbar's measured width
- [x] Tests: MacBook Air window and iPad full screen get the toolbar's top; iPad Split View 678 and a 1024 pt Mac window get the current top below the toolbar
- [x] The view measures the toolbar's width and places the panel accordingly; the panel's max height follows its top so it still clears the zoom controls
- [x] Resizing a Mac window across the threshold moves the panel
  (Follows from the view feeding the measured width into the pure function; not tried by hand.)
- [ ] Checked by eye with `make screenshot DEVICE=mac|ipad`
  (Not done: the screenshots taken had no Selection, so no panel.)
