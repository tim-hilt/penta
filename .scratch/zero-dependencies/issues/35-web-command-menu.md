# 35: The Command Menu uses our web bindings

Spec: .scratch/zero-dependencies/spec.md
**ADRs:** ADR-0014, ADR-0016

**What to build:** The Command Menu in the web app goes through the generated bindings, and the temporary bridge for stores is gone.

**Blocked by:** 34

**Status:** ready-for-agent

- [ ] All of the Command Menu moves; its `wasm-bindgen` declarations are gone
- [ ] The bridge from ticket 31 and its tests are removed; no trace of it is left
- [ ] `make check` and `make web-test-browser` pass
