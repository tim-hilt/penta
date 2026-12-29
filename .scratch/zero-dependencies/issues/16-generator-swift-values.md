# 16: Strings, lists, enums and errors in Swift: pictures and Drawing names

Spec: .scratch/zero-dependencies/spec.md
**ADRs:** ADR-0007, ADR-0017

**What to build:** The Swift backend carries every value type. Pictures and the Drawing names are the first to use them, and a test interface proves the rest.

**Blocked by:** 15

**Status:** ready-for-agent

- [ ] Strings, bytes, optionals, lists, records, enums with and without fields, nested in any way, and errors thrown as typed Swift errors
- [ ] One buffer per call in a documented layout; all `unsafe` code is in one small hand-written runtime per language, and generated code only calls it
- [ ] Reading is bounds-checked, and a buffer is freed exactly once on every path, also when Swift throws
- [ ] Generated types keep today's conformances (`Equatable`, `Hashable`, `Sendable`, `Error`), as far as they are used
- [ ] `make bindings-test`, part of `make check`, round-trips a test-only interface between Rust and Swift outside the app: empty, large, nested and non-ASCII values, extreme numbers, NaN, every optional; under Address Sanitizer, and with a check that nothing leaks. The test interface never ships
- [ ] A benchmark compares both generators for small values, long strings and large lists of records; ours is no slower, or is fixed before this ticket is done
- [ ] Pictures and Drawing names use it, and their `uniffi` declarations are gone
- [ ] `make check`, `make test` and the affected tests of `make test-ios` pass
