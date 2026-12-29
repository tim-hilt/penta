# 04: System calls declared once, without `libc`

Spec: .scratch/zero-dependencies/spec.md
**ADRs:** ADR-0017

**What to build:** The write barrier and the thread priority are safe functions in `penta-base`, next to the system calls it already declares. `penta-books` and `penta-cloud` use them, and the write barrier no longer exists twice.

**Blocked by:** 01

**Status:** in-review

- [x] No crate of the workspace depends on `libc` directly; it leaves the allowlist only with `uniffi` (ticket 28), whose generator still needs it
- [x] The declarations are checked against the SDK's headers (types, constants, variadic arguments, which arm64 passes differently), and each `unsafe` block states why it is sound
- [x] A failing barrier surfaces as the system's error, as before
- [x] What the write barrier falls back to where it isn't available is as before
- [x] Tests cover a durable write, the error of a bad descriptor and the lowered priority of a thread
- [x] The wasm build still works
- [x] `make check` passes
