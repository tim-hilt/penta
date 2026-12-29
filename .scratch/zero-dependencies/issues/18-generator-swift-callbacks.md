# 18: Callbacks in Swift: the CLI mode

Spec: .scratch/zero-dependencies/spec.md
**ADRs:** ADR-0007, ADR-0043

**What to build:** The Swift backend lets Rust call objects that Swift implements. The CLI's host is the first to use it.

**Blocked by:** 17

**Status:** ready-for-agent

- [ ] A callback interface becomes a Swift protocol and a Rust trait implementation; methods take and return every value type and objects, and can throw typed errors
- [ ] Callable from any thread; Swift's object lives until Rust drops its last reference, and is released exactly once
- [ ] An error a callback isn't declared to throw can't be written in Swift; nothing unwinds across the boundary
- [ ] The test interface covers calls from other threads, returned values, thrown errors, calls back into Rust from within a callback, and release, under both sanitizers
- [ ] The CLI mode uses it, and its `uniffi` declarations are gone
- [ ] `make check`, `make test` and the affected tests of `make test-ios` pass
