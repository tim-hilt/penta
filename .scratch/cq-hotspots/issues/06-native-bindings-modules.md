# 06: Native bindings: one module per concern

Spec: .scratch/cq-hotspots/spec.md
**ADRs:** ADR-0007, ADR-0014, ADR-0017

**What to build:** Point 3, native half. The native bindings' root module shrinks to module declarations and shared plumbing (errors, the text measurer port). Cloud sign-in, Sync and its observer move to a cloud module. The Drawing Editor, Geometry, its value types and the Drawing helpers move to a Drawing module. The Context modules stay. This is a pure move: Swift sees exactly the same names.

**Blocked by:** 01, 04, 05

**Status:** ready-for-agent

- [ ] The generated Swift bindings declare the same public names before and after (only ordering may differ)
- [ ] The root module holds no cloud or Drawing code
- [ ] `CoreBindingsTests` and the full `make test` pass
- [ ] `make check` passes
