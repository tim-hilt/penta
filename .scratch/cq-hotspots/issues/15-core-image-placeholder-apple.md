# 15: The core describes the image placeholder; the Apple apps draw it

Spec: .scratch/cq-hotspots/spec.md
**ADRs:** Drawings ADR-0007, ADR-0008, ADR-0010

**What to build:** Point 6, core and Apple. Each image's Geometry carries its placeholder fills: a box path, then the icon paths (Excalidraw's two Font Awesome icons), in the image's own frame, with display colours for light or dark. The Apple Canvas draws them, transformed like the image, while it has no pixels for the file. It drops its own SVG path parser and placeholder. The web app's Geometry reader is updated to the new layout but keeps its own placeholder until 16. No binding call is added.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] Drawing crate tests (test first), with expected values ported from the Swift and TS placeholder tests: box fills; icon capped at 100 Scene units and 40% of the shorter side; no icon for an empty box; the crossed-out icon on error; dark colours in dark mode
- [ ] The image module's comment no longer calls the placeholder the client's job
- [ ] `ImageRenderingTests` and `CanvasReferenceTests` pass without re-recording
- [ ] The Swift SVG path parser and placeholder port are deleted
- [ ] The web tests still pass
- [ ] `make check` passes
