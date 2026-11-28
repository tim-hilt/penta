# 08: Remove Active and Backlog from the core and bindings

Spec: .scratch/lists-and-sort/spec.md
**ADRs:** ADR-0025

**What to build:** Delete `Planning` and everything that takes it from the core and both bindings: listing Active or Backlog, `plan`, the planning argument of create, `SubtaskNotPlannable`, and the shims from ticket 05. Nothing visible changes.

**Blocked by:** 06, 07

**Status:** done

- [x] No planning concept is left in the core, the bindings, Apple or the web
- [x] `make check` and the web tests pass
