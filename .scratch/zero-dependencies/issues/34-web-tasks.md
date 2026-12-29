# 34: Tasks use our web bindings

Spec: .scratch/zero-dependencies/spec.md
**ADRs:** ADR-0014, ADR-0016

**What to build:** Tasks, Filters, Quick Add and renaming a Tag in the web app go through the generated bindings.

**Blocked by:** 32, 33

**Status:** ready-for-agent

- [ ] All of Tasks moves, including renaming a Tag, which takes the stores directly; its `wasm-bindgen` declarations and needless `free()` calls are gone
- [ ] Listing 1,000 Tasks from TypeScript is measured before and after and no slower
- [ ] `make check` and `make web-test-browser` pass
