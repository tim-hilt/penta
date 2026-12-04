# 10: Tune the swipe from recorded touches, and measure its frames

Spec: .scratch/context-edge-swipe/spec.md
**ADRs:** ADR-0039

**What to build:** A debug-only recorder (absent from release builds) saves the touches of Context Swipes and row swipes on the iPhone 15 Pro. From a session of real use, set the edge width, distance, flick speed and two-Context speed in `ContextSwipe`, and keep the traces as fixtures replayed against its decisions. Measure the drag with Instruments' animation hitches on a release build.

**Blocked by:** 03, 07

**Status:** ready-for-human

- [ ] Recorder is not in release builds (checked by build size and symbols)
- [ ] Traces kept as unit test fixtures, each replayed to its expected decision
- [ ] Constants updated where the traces disagree with them, with the reason in the commit
- [ ] No dropped frames during an edge drag on the iPhone 15 Pro, release build
- [ ] `make check` passes
