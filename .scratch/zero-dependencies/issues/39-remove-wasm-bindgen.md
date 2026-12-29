# 39: Remove `wasm-bindgen`

Spec: .scratch/zero-dependencies/spec.md
**ADRs:** ADR-0014, ADR-0016

**What to build:** Nothing is bound by `wasm-bindgen` any more, so the crate and its command-line tool go.

**Blocked by:** 35, 37, 38

**Status:** ready-for-agent

- [ ] `wasm-bindgen` and all crates only it needed are gone from `Cargo.lock` and the allowlist
- [ ] `make web-wasm` needs only `cargo`; installing the tool goes from the build script, and downloading it from the web image's Dockerfile, whose image is built once to check
- [ ] The web profile strips the wasm itself: no names, producers or custom sections are shipped
- [ ] Our JavaScript is minified and tree-shaken by the bundler; exports nobody calls aren't in the wasm
- [ ] The web app's `.wasm` and JavaScript together are no larger than the baseline, raw and gzipped
- [ ] ADR-0014 and the comments describe what is there now
- [ ] `make check` and `make web-test-browser` pass
