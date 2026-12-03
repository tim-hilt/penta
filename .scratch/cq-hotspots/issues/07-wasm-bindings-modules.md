# 07: Wasm bindings: the same modules as the native ones

Spec: .scratch/cq-hotspots/spec.md
**ADRs:** ADR-0014, ADR-0016

**What to build:** Point 3, web half. The wasm bindings get the module layout from 06, with the same module names. The root keeps only module declarations, the enum-mirroring macro and the start hook. Drawing and cloud (DAV exchange, protocol, Sync run and schedule) move out. This is a pure move: TS sees exactly the same names.

**Blocked by:** 02, 04, 05, 06

**Status:** ready-for-agent

- [ ] The wasm `.d.ts` declares the same public names before and after (only ordering may differ)
- [ ] The two binding crates' module names match one to one
- [ ] `make web-test` and `make web-test-browser` pass
- [ ] `make check` passes
