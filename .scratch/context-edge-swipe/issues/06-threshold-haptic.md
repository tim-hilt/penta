# 06: A haptic tick when a Context Swipe passes its threshold

Spec: .scratch/context-edge-swipe/spec.md
**ADRs:** ADR-0039

**What to build:** On iPhone, while a Context Swipe (mid-screen or edge) is dragged, a light haptic plays when letting go would now switch, and again when it would now cancel. The selection haptic on completion stays. `ContextSwipe` gains the pure "would complete" query from the current translation and velocity.

**Blocked by:** 02

**Status:** ready-for-agent

- [ ] Unit tests (test first): the query crosses at the same point `completes` decides on release, both ways
- [ ] No tick at the ends where the screen only resists
- [ ] Checked by hand on a device: one tick per crossing, none while jittering at the threshold
- [ ] `make check` passes
