# 06: Retire Favorites

Spec: .scratch/filter-navigation/spec.md
**ADRs:** ADR-0024, ADR-0025

**What to build:** Favorite is gone everywhere: no Favorite mark or toggle in the Filters list on Apple or the web, and no Favorite in the Tasks store. New Filter files are written without `favorite:`; existing files with `favorite: true` still read and merge, and older Devices read a missing field as false. ADR-0024 gets an "Amended" note. Spec stories 7, 49–50.

**Blocked by:** 01, 04

**Status:** ready-for-agent

- [ ] The store's listed Filter has no `favorite`; setting it is removed (Rust, wasm bindings, Apple bindings)
- [ ] New Filter files carry no `favorite:`; Rust tests: a file with `favorite: true` reads, merges and Syncs
- [ ] Apple and web Filters lists show no star and no Favorite menu entry
- [ ] No "Favorite" left in the code or the UI strings (`rg -i favorite`), apart from the tests of old files
- [ ] ADR-0024 gets "Amended by" pointing at this spec's decision
- [ ] `make check` passes
