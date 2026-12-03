# 13: Resizing one Element and many share one "new box" rule

Spec: .scratch/cq-hotspots/spec.md
**ADRs:** Drawings ADR-0006

**What to build:** Point 5. One pure rule, given a box, a handle, the pointer, from-centre and keep-ratio, returns the new width, height, anchor and flips, or nothing if the box would collapse. Resizing one Element and resizing many both use it, and each keeps its own rules for texts, turned Elements and groups. Resizing behaves exactly as today. Where the two differ on purpose, as Excalidraw's do, share only the identical part and comment why.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] Tests for the rule first: each handle, from-centre, keep-ratio, flipping past the anchor, a collapsing box
- [ ] The transform module's existing resize tests pass unchanged
- [ ] `cq functions` shows both resize functions with clearly lower cognitive complexity than today (49 and 31)
- [ ] `make check` passes
