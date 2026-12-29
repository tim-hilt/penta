# 38: Cloud Backing uses our web bindings

Spec: .scratch/zero-dependencies/spec.md
**ADRs:** ADR-0014, ADR-0016

**What to build:** Cloud Backing in the web app goes through the generated bindings; sending stays with `fetch`.

**Blocked by:** 31

**Status:** ready-for-agent

- [ ] The WebDAV protocol, the Sync run, round and schedule and their types move; the `wasm-bindgen` declarations and needless `free()` calls are gone
- [ ] Taking a request's or a result's bytes still moves them out rather than copying twice
- [ ] Connecting and Syncing is tested in a headless browser against `rclone serve webdav --allow-origin`
- [ ] `make check` and `make web-test-browser` pass
