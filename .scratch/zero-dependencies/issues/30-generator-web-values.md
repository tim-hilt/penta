# 30: Strings, lists, enums and errors on the web: pictures and Drawing names

Spec: .scratch/zero-dependencies/spec.md
**ADRs:** ADR-0014, ADR-0016

**What to build:** The web backend carries every value type. Pictures and the Drawing names are the first to use them, and a test interface proves the rest.

**Blocked by:** 16, 29

**Status:** done

- [x] The same value types and buffer layout as the Swift backend; the Rust side of the runtime is shared, not copied
- [x] Views onto wasm memory are renewed when memory grows, also when it grows during a call; tested on purpose
- [x] Lone surrogates in JavaScript strings are handled as today; integers above 32 bits have one documented representation, as today
- [x] Errors are thrown as `Error` with the same messages
- [x] Enums keep their TypeScript form, and optionals stay `undefined`
- [x] The test interface is round-tripped in Vitest, with a check that wasm memory is given back; it never ships
- [x] A benchmark compares both generators as in ticket 16; ours is no slower, or is fixed before this ticket is done
- [x] Pictures and Drawing names use it, and their `wasm-bindgen` declarations are gone
- [x] `make check` and `make web-test-browser` pass

## Comments

- ADR-0049 (Web, Values). The Rust runtime is shared: `crates/bindgen/src/codec` (`wire.rs`: layout, `Reader`, `Writer`, `Encode`, `Decode`; `mod.rs`: the glue for records and enums, `Direct`, `rust_type`), with `apple/runtime.rs` and `web/runtime.rs` adding how bytes cross. JavaScript: `web/runtime.js`, writing straight into wasm memory.
- Errors are `new Error(message)` with the `Display` of the core's error, so `error` declarations need no shape on the web. Enums with fields are frozen objects with a `tag` and their fields; an optional of an optional is refused (`undefined` can't tell them apart). Lists are arrays (`Vec<u32>` was a `Uint32Array`), so `drawingNames` gives `undefined` where it gave `""`; the call sites changed.
- Test interface: `crates/bindings-test/interface` (web and Apple) and `interface-apple` (objects, callbacks, optionals of optionals); `penta-bindgen` takes several interface directories (`<backend> <out-dir> <interface-dir>...`) and `web-standalone` loads the wasm without `wasm-bindgen`. `make web-test` builds it as wasm (`scripts/build-web-bindings-test.sh`, `target/web-bindings-test`, never shipped) for `web/src/bindings/Bindings.test.ts`: round trips, lone surrogates, BigInt, growth during a call (`growWhileRunning`), allocations given back.
- Benchmark: `make web-bindings-bench` (in `make bench`), ours over `wasm-bindgen`: scalar 1.00, enum 0.70, records of numbers 0.62, short strings 0.90, 10 MB ASCII 1.01, non-ASCII 1.00, 200,000 records 0.31. A first version was up to 1.7 over on short strings: values are now written into wasm memory directly, results are given as pointer and length, and views are renewed by a detached check.
- `make check` and `make web-test-browser` pass; the Docker CGI test was skipped (Docker not running). `make sizes` not rerun: the web `.wasm` is 1,671,063 bytes raw before the bundler (was 1,672,234 after it in ticket 29's comment).
- Review: `make sizes` (2026-12-30), against ticket 29: Mac and iOS unchanged, web `.wasm` 1,671,063 (−1,171), JavaScript 396,830 (−508). `make web-test-browser` passes (209). The web glue's pass-through `drawing_name::free` went; the interface names `penta_drawing::name::free`, as the Apple one does.
