# 29: Bindings generator: the Accent Color reaches the web app

Spec: .scratch/zero-dependencies/spec.md
**ADRs:** ADR-0014, ADR-0016

**What to build:** Tracer for the web backend: the generator writes wasm exports in Rust, and JavaScript with TypeScript declarations. The Accent Color uses them in the web app, side by side with everything `wasm-bindgen` still binds.

**Blocked by:** 15

**Status:** in-review

- [x] Functions with numbers and booleans, and records of them, from the same interface format, with documentation in the TypeScript declarations
- [x] Records become plain read-only objects that need no `free()`; calls to it on them go. Names and types are otherwise as today
- [x] The app imports one module, and loading stays one step, in the browser, in Vitest and in the bundler
- [x] Both generators work on one wasm module: the `wasm-bindgen` tool must keep our exports and imports. If that proves impossible, note why in the ADR and don't stop: the app stays on `wasm-bindgen` alone, each Context's ticket generates its bindings and tests them outside the app, and ticket 39 switches the app over at once. Reword the affected tickets accordingly
- [x] `make web-wasm` generates everything; output is deterministic
- [x] `make sizes` is recorded under Comments; it may grow only by what two binding runtimes side by side cost, which is noted and gone by ticket 39
- [x] `make check` and `make web-test-browser` pass

## Comments

- ADR-0049 (Web). `crates/bindgen/src/web` (`Web::new` refuses what isn't generated yet, naming it; Rust, JavaScript, declarations; `runtime.rs`, `runtime.js`); interface in `crates/web/interface/accent.bind`, Rust glue from `crates/web/build.rs`, `penta.js` and `penta.d.ts` from `make web-wasm` (`penta-bindgen web`). The command now takes `apple|web`.
- Both generators work on one wasm module: `wasm-bindgen` keeps the `penta_web_*` exports. `penta.js` wraps its `init` and re-exports everything, so the app imports `generated/penta.js` only. Nothing to reword in later tickets.
- `make sizes` (2026-12-30), against ticket 28: Mac and iOS unchanged, web `.wasm` 1,672,234 (+449), JavaScript 397,338 (+410). That is the second runtime's cost; it goes with ticket 39.
- Tests: `Core.test.ts` (frozen records without `free()`, numbers and booleans), bindgen unit tests; `make check` and `make web-test-browser` pass.
