# 06: Drawings: split the Gallery

Spec: .scratch/multiple-windows/spec.md
**ADRs:** ADR-0046

**What to build:** The Gallery, created once per window today, splits in two. The Drawings, their thumbnails, Sync status and folder watching become app-wide and are created once. The open Drawing and file picking move into the Window state. The Canvas and Drawing File menus act on the focused Window's open Drawing. Nothing visible changes in the one window.

**Blocked by:** 01

**Status:** ready-for-agent

- [ ] Unit test: two Window states over the same Drawings each keep their own open Drawing.
- [ ] Unit test: a Drawing added or renamed through one Window state shows in the other's Gallery.
- [ ] The Drawings folder is watched, and its thumbnails made, once for the app, however many Window states exist.
- [ ] The Canvas and Drawing File menus act on the focused Window.
- [ ] `GalleryTests` is moved to whichever side owns each behaviour and passes; `GalleryFlowUITests` passes; `make check` passes.
