# 02: Rename `penta-core` to `penta-drawing`

Spec: .scratch/contexts/spec.md
**ADRs:** ADR-0001, ADR-0009

**Blocked by:** None (can start immediately)

**Status:** done

**What to build:** Prefactor, no behaviour change. The Drawing engine's crate is named for its Context: `penta-core` becomes `penta-drawing`, everywhere it is mentioned (manifests, bindings, web bindings, Makefile, scripts, Swift and TypeScript imports, docs). The Drawings glossary and the Drawing-only ADRs (0002–0010, 0013) move beside the crate, keeping their numbers, and every reference to them follows.

- [x] The crate, its directory and all references use the new name; no mention of `penta-core` remains outside history
- [x] The Drawings glossary sits beside the crate and the glossary map points to it
- [x] ADRs 0002–0010 and 0013 sit beside the crate with their numbers; links from other ADRs, specs, docs and code comments resolve
- [x] The ADR-0009 dependency check targets the renamed crate
- [x] `make check`, the Apple tests and the web tests pass unchanged
