# 17: Objects in Swift: Notes

Spec: .scratch/zero-dependencies/spec.md
**ADRs:** ADR-0007, ADR-0017

**What to build:** The Swift backend carries objects. Notes is the first Context to use them.

**Blocked by:** 16

**Status:** ready-for-agent

- [ ] Constructors that may throw, methods, getters, objects as arguments, results, fields and in optionals and lists
- [ ] Reference counted in Rust, released in `deinit`, and usable from several threads as today; the Rust type must be `Send + Sync`, or it doesn't compile
- [ ] Passing an object keeps it alive for the call, also when its last Swift reference goes meanwhile
- [ ] The test interface covers lifetimes, identity, throwing constructors and use from many threads, under Address and Thread Sanitizer
- [ ] All of Notes uses it, and its `uniffi` declarations are gone
- [ ] Functions still bound by `uniffi` that take a Note store (renaming a Tag, the Command Menu) get it through one small, documented bridge for all stores, which ticket 22 removes
- [ ] `make bench` shows no regression; `make sizes` is recorded under Comments; it may grow only by what two binding runtimes side by side cost, which is noted and gone by ticket 28
- [ ] `make check`, `make test` and the affected tests of `make test-ios` pass
