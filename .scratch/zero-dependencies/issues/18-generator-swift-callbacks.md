# 18: Callbacks in Swift: the CLI mode

Spec: .scratch/zero-dependencies/spec.md
**ADRs:** ADR-0007, ADR-0043

**What to build:** The Swift backend lets Rust call objects that Swift implements. The CLI's host is the first to use it.

**Blocked by:** 17

**Status:** in-review

- [x] A callback interface becomes a Swift protocol and a Rust trait implementation; methods take and return every value type and objects, and can throw typed errors
- [x] Callable from any thread; Swift's object lives until Rust drops its last reference, and is released exactly once
- [x] An error a callback isn't declared to throw can't be written in Swift; nothing unwinds across the boundary
- [x] The test interface covers calls from other threads, returned values, thrown errors, calls back into Rust from within a callback, and release, under both sanitizers
- [x] The CLI mode uses it, and its `uniffi` declarations are gone
- [x] `make check`, `make test` and the affected tests of `make test-ios` pass

## Comments

- ADR-0049 (Callbacks) documents the design. A callback is a `Sendable` Swift protocol and a Rust proxy of the core's trait: Swift passes a retained box and the address of a vtable it allocates once; Rust calls `release` when the last `Arc` of the proxy goes. A method takes one buffer and gives one back (made by `penta_buffer_copy`); objects Swift returns are retained for Rust (`retain`, `Reader::adopting`). A callback may only be a parameter of a function or method; the checker says so otherwise.
- Errors are typed throws (`throws(Failure)`), so an undeclared error can't be written; `make bindings-test` compiles `crates/bindings-test/swift/rejects/*.swift`, which try, and expects each to fail for its reason.
- `make bindings-test` covers every kind of value both ways, errors, objects in both directions, calls from 16 threads (and from Swift's threads into Rust that call back), a call back into the core from within a callback, and release (last reference on another thread, Swift's going first), under Address and Thread Sanitizer.
- The CLI host (`interface/cli.bind`) is a callback; `uniffi` no longer declares anything of it. `HttpTransport` is still `uniffi`'s (Cloud, ticket 27), so the host sends itself (`send`) with transport records under the names `CliRequest`, `CliAnswer`, `CliHeader`, `CliSendError`, over the same Rust types; `HttpTransport.send(forCLI:)` in `CLIMode.swift` and `HostTransport` in `cli.rs` bridge them, and both go with ticket 27.
- Swift opens an `any Protocol` that is passed to a generic `T`, which boxed the concrete type and made `AppCliHost` crash in the test host; `callbackHandle(_:as:)` names `T`.
- `make check`, `make test`, the CLI and Cloud suites of `make test-ios` and `make bindings-bench` (0.23, 0.08, 0.75, 0.78, 0.99, 0.11) pass. The web Docker CGI test was skipped (Docker not running).
