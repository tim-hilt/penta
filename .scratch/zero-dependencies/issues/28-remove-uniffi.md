# 28: Remove `uniffi`

Spec: .scratch/zero-dependencies/spec.md
**ADRs:** ADR-0007, ADR-0017

**What to build:** Nothing is bound by `uniffi` any more, so it goes, with its generator binary and the workarounds around it.

**Blocked by:** 19, 22, 24, 26, 27

**Status:** ready-for-agent

- [ ] `uniffi`, `libc` and all crates only `uniffi` needed are gone from `Cargo.lock` and the allowlist, which now holds only what `wasm-bindgen` needs
- [ ] The generator binary, its feature, the rewriting of `public` with `sed` and the release profile's entries for it are gone
- [ ] The build script, comments and ADR-0007 describe what is there now
- [ ] A clean `make core-apple` is timed before and after
- [ ] `make bench` shows no regression; `make sizes` is recorded under Comments and nothing grew, compared with the baseline too
- [ ] `make check`, `make test` and the affected tests of `make test-ios` pass, and `make test-ui` once in full
