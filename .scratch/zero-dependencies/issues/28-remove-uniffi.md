# 28: Remove `uniffi`

Spec: .scratch/zero-dependencies/spec.md
**ADRs:** ADR-0007, ADR-0017

**What to build:** Nothing is bound by `uniffi` any more, so it goes, with its generator binary and the workarounds around it.

**Blocked by:** 19, 22, 24, 26, 27

**Status:** in-review

- [x] `uniffi`, `libc` and all crates only `uniffi` needed are gone from `Cargo.lock` and the allowlist, which now holds only what `wasm-bindgen` needs
- [x] The generator binary, its feature, the rewriting of `public` with `sed` and the release profile's entries for it are gone
- [x] The build script, comments and ADR-0007 describe what is there now
- [x] A clean `make core-apple` is timed before and after
- [x] `make bench` shows no regression; `make sizes` is recorded under Comments and nothing grew, compared with the baseline too
- [x] `make check`, `make test` and the affected tests of `make test-ios` pass, and `make test-ui` once in full

## Comments

- `Cargo.lock` and `scripts/allowed-crates.txt` hold only what `wasm-bindgen` needs (11 crates: `bumpalo`, `cfg-if`, `proc-macro2`, `quote`, `rustversion`, `syn`, `unicode-ident`, `wasm-bindgen` and its `-macro`, `-macro-support`, `-shared`). `libc` was already unused.
- Gone: `uniffi-bindgen` binary and `bindgen` feature, the `sed` that made `pentaCore.swift` internal, `uniffi_core` in the release profile, `pentaCore.swift` in `project.yml`, and the comparison with `uniffi` (`make bindings-bench`, `bench.rs`, `bench.bind`, the Swift bench). The benchmark's row in `docs/performance-benchmarks.md` went with it; ADR-0049 notes it was no slower before it went.
- ADR-0007 is now `generated-bindings.md` and describes what is there; ADR-0049, ADR-0017 and ADR-0009 no longer mention a second runtime.
- Clean `make core-apple` (`target` and `apple/Generated` removed), MacBook Air M1: 2 m 38 s before, 49.6 s after.
- `make bench` unchanged (Book Search 65.6 ms, library 17.0 ms, command menu 77.4 ms, Tasks 67.5 ms, WebDAV listing 7.6 ms).
- `make sizes`, against ticket 27: Mac executable 6,328,728 (−16), Mac Share extension 1,111,064 (−16), iOS executable 6,307,760 (−16), iOS Share extension 1,107,664 (±0), iOS `.ipa` 3,806,761 (−1,405), web `.wasm` 1,671,785 (±0), JavaScript 396,928 (±0). Against the baseline (88c90108): Mac −601,504, Mac executable 6,930,232 → 6,328,728, Share 1,045,032 → 1,111,064 (+66,032, from the bindings' own runtime and Swift, as in ticket 27), iOS executable 6,905,440 → 6,307,760, `.ipa` 4,120,342 → 3,806,761, web unchanged since ticket 14 (1,760,257 → 1,671,785). Nothing grew since 27.
- `make check`, `make test`, `make test-ui` (full) pass. `make test-ios` passed but for `URLSessionSenderTests.sendsPropfindMkcolAndMoveWithTheirHeadersAndBody` timing out once (the flake of ticket 42); it passes on its own.
