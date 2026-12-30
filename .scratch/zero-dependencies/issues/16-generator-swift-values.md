# 16: Strings, lists, enums and errors in Swift: pictures and Drawing names

Spec: .scratch/zero-dependencies/spec.md
**ADRs:** ADR-0007, ADR-0017

**What to build:** The Swift backend carries every value type. Pictures and the Drawing names are the first to use them, and a test interface proves the rest.

**Blocked by:** 15

**Status:** in-review

- [x] Strings, bytes, optionals, lists, records, enums with and without fields, nested in any way, and errors thrown as typed Swift errors
- [x] One buffer per call in a documented layout; all `unsafe` code is in one small hand-written runtime per language, and generated code only calls it
- [x] Reading is bounds-checked, and a buffer is freed exactly once on every path, also when Swift throws
- [x] Generated types keep today's conformances (`Equatable`, `Hashable`, `Sendable`, `Error`), as far as they are used
- [x] `make bindings-test`, part of `make check`, round-trips a test-only interface between Rust and Swift outside the app: empty, large, nested and non-ASCII values, extreme numbers, NaN, every optional; under Address Sanitizer, and with a check that nothing leaks. The test interface never ships
- [x] A benchmark compares both generators for small values, long strings and large lists of records; ours is no slower, or is fixed before this ticket is done
- [x] Pictures and Drawing names use it, and their `uniffi` declarations are gone
- [x] `make check`, `make test` and the affected tests of `make test-ios` pass

## Comments

- ADR-0049 (Values) documents the layout; runtimes are `crates/bindgen/src/apple/runtime.rs` and `runtime.swift`, the only `unsafe`, embedded in the generated output. `make bindings-test` (in `make check`) runs `crates/bindings-test` under Address Sanitizer; leaks are counted with a counting allocator, as LeakSanitizer doesn't exist for arm64 macOS.
- Design choices: records of numbers also go through the buffer (one path); `string`/`bytes` parameters are borrowed, the strings Swift wrote aren't validated again; a function giving only text or bytes gives them as the whole buffer. Both made long strings no slower than `uniffi`.
- `make bindings-bench` (also in `make bench`), ours over `uniffi`: scalar calls 0.25, records of numbers 0.08, short strings 0.77, 10 MB ASCII 0.81, 3M non-ASCII characters 0.98, 200,000 records 0.11. Fails above 1.1; goes with ticket 28.
- Pictures and Drawing names are on the generator; `uniffi` declarations gone. Tests: `make check`, `make test`, and `DrawingStoreTests` and `ImageImporterTests` on the iOS simulator pass. `make sizes` not rerun. The web Docker CGI test was skipped (Docker not running).
