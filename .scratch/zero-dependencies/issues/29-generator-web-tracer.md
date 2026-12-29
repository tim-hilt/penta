# 29: Bindings generator: the Accent Color reaches the web app

Spec: .scratch/zero-dependencies/spec.md
**ADRs:** ADR-0014, ADR-0016

**What to build:** Tracer for the web backend: the generator writes wasm exports in Rust, and JavaScript with TypeScript declarations. The Accent Color uses them in the web app, side by side with everything `wasm-bindgen` still binds.

**Blocked by:** 15

**Status:** ready-for-agent

- [ ] Functions with numbers and booleans, and records of them, from the same interface format, with documentation in the TypeScript declarations
- [ ] Records become plain read-only objects that need no `free()`; calls to it on them go. Names and types are otherwise as today
- [ ] The app imports one module, and loading stays one step, in the browser, in Vitest and in the bundler
- [ ] Both generators work on one wasm module: the `wasm-bindgen` tool must keep our exports and imports. If that proves impossible, note why in the ADR and don't stop: the app stays on `wasm-bindgen` alone, each Context's ticket generates its bindings and tests them outside the app, and ticket 39 switches the app over at once. Reword the affected tickets accordingly
- [ ] `make web-wasm` generates everything; output is deterministic
- [ ] `make sizes` is recorded under Comments; it may grow only by what two binding runtimes side by side cost, which is noted and gone by ticket 39
- [ ] `make check` and `make web-test-browser` pass
