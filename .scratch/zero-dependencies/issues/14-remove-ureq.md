# 14: Remove `ureq` and its TLS

Spec: .scratch/zero-dependencies/spec.md
**ADRs:** ADR-0012, ADR-0016

**What to build:** Nothing sends through `ureq` any more, so it goes, with `native-tls`, `rustls` and everything they brought.

**Blocked by:** 04, 05, 06, 08, 10, 12, 13

**Status:** ready-for-agent

- [ ] `ureq`, `miniz_oxide` and all crates only they needed are gone from `Cargo.lock` and the allowlist, which now holds only what `uniffi` (`libc` among it) and `wasm-bindgen` need
- [ ] Code for native builds that aren't Apple's is gone where nothing uses it; the `native` feature is renamed or removed if it no longer describes a real difference
- [ ] ADR-0012's numbers are followed up with the sizes now
- [ ] `make bench` shows no regression; `make sizes` is recorded, and the Mac app is clearly smaller than the baseline
- [ ] `make check`, `make test` and the affected tests of `make test-ios` pass
