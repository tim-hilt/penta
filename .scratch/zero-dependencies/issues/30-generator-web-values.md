# 30: Strings, lists, enums and errors on the web: pictures and Drawing names

Spec: .scratch/zero-dependencies/spec.md
**ADRs:** ADR-0014, ADR-0016

**What to build:** The web backend carries every value type. Pictures and the Drawing names are the first to use them, and a test interface proves the rest.

**Blocked by:** 16, 29

**Status:** ready-for-agent

- [ ] The same value types and buffer layout as the Swift backend; the Rust side of the runtime is shared, not copied
- [ ] Views onto wasm memory are renewed when memory grows, also when it grows during a call; tested on purpose
- [ ] Lone surrogates in JavaScript strings are handled as today; integers above 32 bits have one documented representation, as today
- [ ] Errors are thrown as `Error` with the same messages
- [ ] Enums keep their TypeScript form, and optionals stay `undefined`
- [ ] The test interface is round-tripped in Vitest, with a check that wasm memory is given back; it never ships
- [ ] A benchmark compares both generators as in ticket 16; ours is no slower, or is fixed before this ticket is done
- [ ] Pictures and Drawing names use it, and their `wasm-bindgen` declarations are gone
- [ ] `make check` and `make web-test-browser` pass
