# 11: Web Canvas setup as named steps

Spec: .scratch/cq-hotspots/spec.md
**ADRs:** ADR-0014

**What to build:** Point 4. The web Canvas setup (about 276 lines in one function) becomes a short top-level function that calls one named function per step: renderer, input, toolbars, Sync of the open Drawing. State shared between steps goes into one context object, not long parameter lists. Nothing the user sees changes.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] No step function is longer than about 80 lines
- [ ] `make web-test` and `make web-test-browser` pass; the Canvas reference tests need no re-recording
- [ ] `make check` passes
