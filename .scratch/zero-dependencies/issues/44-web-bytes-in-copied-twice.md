# 44: Large bytes into the web core are copied twice

Spec: .scratch/zero-dependencies/spec.md
**ADRs:** ADR-0014, ADR-0049

**Status:** needs-triage

Found in the review of tickets 36–40. A `bytes` parameter is borrowed from the block that JavaScript writes (`&[u8]`), so a core function that keeps the bytes copies them once more. `wasm-bindgen` wrote a `Vec<u8>` parameter straight into memory the core then owned.

This hits Cloud Backing in the web app (`crates/web/src/cloud.rs`): `DavExchange::answer` (every download, Books included), `WebDavProtocol::put` and `SyncRun::answer_bytes`/`answer_synced`. A download of n bytes now peaks at 2n in wasm memory instead of n, and wasm memory never shrinks.

- [ ] A `bytes` parameter that the core keeps crosses into wasm memory once, e.g. in a block of its own that Rust adopts as the `Vec<u8>`
- [ ] Tested in `web/src/bindings`: what the core keeps is the block JavaScript wrote
