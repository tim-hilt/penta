# 01: Split the cloud crate's native code behind a `native` feature

Spec: .scratch/web-cloud-backing/spec.md
**ADRs:** ADR-0016, ADR-0012

**Blocked by:** None (can start immediately)

**Status:** in-review

**What to build:** The cloud crate builds for the web. Everything that needs the operating system or a blocking network (ureq, TLS, `libc`, the directory storage, iCloud Drive, Google Drive, OneDrive, the blocking Sync runners) sits behind a `native` feature, on by default, and the crate builds without it for `wasm32-unknown-unknown`. Nothing changes for the native app.

- [x] A `native` feature, on by default, gates the I/O-bound parts of the cloud crate and their dependencies
- [x] The crate builds without `native` for `wasm32-unknown-unknown`, and `make check` runs that build
- [x] The bindings and the Apple app build and behave as before; all cloud crate tests pass unchanged
