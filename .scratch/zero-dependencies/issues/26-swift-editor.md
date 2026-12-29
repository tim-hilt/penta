# 26: The Editor uses our Swift bindings

Spec: .scratch/zero-dependencies/spec.md
**ADRs:** ADR-0007, ADR-0017

**What to build:** Drawing on the Canvas goes through the generated bindings; geometry keeps its zero-copy path.

**Blocked by:** 18, 25

**Status:** ready-for-agent

- [ ] The Editor, its input, Tool and Properties types, the text measurer callback and Geometry move; the `uniffi` declarations and mirrors, and what ticket 25 left, are gone
- [ ] Geometry is still read from raw buffers without copying; how long a buffer is valid is stated in the interface and holds
- [ ] The calls made on every input event and frame don't allocate for numbers and plain enums, and are measured against `uniffi`'s: no slower
- [ ] Renderer reference images are unchanged, and drawing with the 5,000-Element Benchmark Scene is tested on the simulator; frame rates on a Device are left to ticket 41
- [ ] `make bench` shows no regression; `make sizes` is recorded under Comments; it may grow only by what two binding runtimes side by side cost, which is noted and gone by ticket 28
- [ ] `make check`, `make test` and the affected tests of `make test-ios` pass
