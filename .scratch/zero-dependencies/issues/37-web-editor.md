# 37: The Editor uses our web bindings

Spec: .scratch/zero-dependencies/spec.md
**ADRs:** ADR-0014, ADR-0016

**What to build:** Drawing on the Canvas in the web app goes through the generated bindings, with callbacks into JavaScript and typed-array views for geometry.

**Blocked by:** 36

**Status:** ready-for-agent

- [ ] The web backend gains callbacks (the text measurer) and imported functions (the clock), with exceptions thrown in them handled as today
- [ ] Geometry stays typed-array views onto wasm memory, without copying; when a view becomes invalid is documented and holds when memory grows
- [ ] The Editor, its types, exports and Geometry move; the `wasm-bindgen` declarations, and what ticket 36 left, are gone
- [ ] The clock is set before anything can ask for the time, as the start hook does today
- [ ] The calls made on every input event and frame don't allocate for numbers and plain enums, and are measured before and after: no slower
- [ ] Web renderer reference images are unchanged
- [ ] `make check` and `make web-test-browser` pass
