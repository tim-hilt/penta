# 03: `penta-base`: one home for shared basics

Spec: .scratch/contexts/spec.md
**ADRs:** ADR-0001, ADR-0009, ADR-0016

**Blocked by:** 02

**Status:** done

**What to build:** Prefactor, no behaviour change. A new zero-dependency crate holds what every Context and the cloud crate share: the JSON reader and writer, base64, SHA-256 and the random generator (SplitMix64 seeded from std's `RandomState` and the clock). The copies in `penta-drawing` and `penta-cloud` are removed and use it instead. A new ADR records that Contexts are crates over `penta-base`, with one bindings library, amending ADR-0001 and ADR-0009.

- [x] `penta-base` exists with no dependencies, and the Makefile's dependency check covers it and `penta-drawing`
- [x] JSON, base64, SHA-256 and the random generator exist only in `penta-base`, with their tests in the source files
- [x] The wasm build size doesn't grow
- [x] ADR: Contexts are crates over a shared base, one bindings library
- [x] `make check`, the Apple tests and the web tests pass unchanged
