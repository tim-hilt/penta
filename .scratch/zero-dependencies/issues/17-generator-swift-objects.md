# 17: Objects in Swift: Notes

Spec: .scratch/zero-dependencies/spec.md
**ADRs:** ADR-0007, ADR-0017

**What to build:** The Swift backend carries objects. Notes is the first Context to use them.

**Blocked by:** 16

**Status:** in-review

- [x] Constructors that may throw, methods, getters, objects as arguments, results, fields and in optionals and lists
- [x] Reference counted in Rust, released in `deinit`, and usable from several threads as today; the Rust type must be `Send + Sync`, or it doesn't compile
- [x] Passing an object keeps it alive for the call, also when its last Swift reference goes meanwhile
- [x] The test interface covers lifetimes, identity, throwing constructors and use from many threads, under Address and Thread Sanitizer
- [x] All of Notes uses it, and its `uniffi` declarations are gone
- [x] Functions still bound by `uniffi` that take a Note store (renaming a Tag, the Command Menu) get it through one small, documented bridge for all stores, which ticket 22 removes
- [x] `make bench` shows no regression; `make sizes` is recorded under Comments; it may grow only by what two binding runtimes side by side cost, which is noted and gone by ticket 28
- [x] `make check`, `make test` and the affected tests of `make test-ios` pass

## Comments

- ADR-0049 (Objects) documents the design. An object is a `final class` with a handle (the `Arc`'s address); `deinit` releases it, every call keeps the object and its object arguments alive with `withExtendedLifetime`, and the Rust glue asserts `Send + Sync`. Objects are `Equatable`/`Hashable` by handle, so records with objects keep their conformances. All `unsafe` is still in `runtime.rs` (`borrow`, `share`, `release`).
- `make bindings-test` now also covers objects (`Counter`, `Shelf`, a record with an object, lists and optionals of objects, a throwing constructor, 64 threads, a call that is still in Rust when Swift's last reference goes) and runs again under Thread Sanitizer, without the large values. Rust's code isn't instrumented, so only Swift's side is watched.
- Notes are on the generator (`interface/notes.bind`); `NotesError` is now `Failed { message }`, no longer `uniffi`'s flat error. `first_match` isn't Notes' but shares `TextRange` with Markdown, so it moved to `markdown.rs` and stays on `uniffi` until ticket 19.
- The bridge: `renameTag` and `CommandSearch.start` take the handle of the Note store (`u64`); Swift passes it with `notes.withHandle { … }`. `crates/bindings/src/bridge.rs` is the Rust side. It serves every store the same way and goes with ticket 22.
- `make bench` unchanged (`make bindings-bench`: 0.22, 0.08, 0.77, 0.74, 0.97, 0.11). `make sizes` (2026-12-30), against ticket 15: Mac executable 6,531,384 (+464), Mac Share extension 1,062,472 (+528), iOS executable 6,525,584 (+16,944), iOS Share extension 1,075,824 (+528), iOS `.ipa` 3,901,124 (+9,082), web `.wasm` 1,671,785 (±0), JavaScript 396,928 (±0). This is the second runtime with the values and objects of tickets 16 and 17 next to `uniffi`'s, gone by ticket 28.
- Tests: `make check`, `make test`, and `NotesModelTests`, `NotesWindowTests`, `CommandMenuModelTests`, `TasksModelTests`, `OpenItemsTests` and `CommandRunnerTests` on the iOS simulator pass. The web Docker CGI test was skipped (Docker not running).
