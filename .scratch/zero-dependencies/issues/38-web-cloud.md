# 38: Cloud Backing uses our web bindings

Spec: .scratch/zero-dependencies/spec.md
**ADRs:** ADR-0014, ADR-0016

**What to build:** Cloud Backing in the web app goes through the generated bindings; sending stays with `fetch`.

**Blocked by:** 31

**Status:** done

- [x] The WebDAV protocol, the Sync run, round and schedule and their types move; the `wasm-bindgen` declarations and needless `free()` calls are gone
- [x] Taking a request's or a result's bytes still moves them out rather than copying twice
- [x] Connecting and Syncing is tested in a headless browser against `rclone serve webdav --allow-origin`
- [x] `make check` and `make web-test-browser` pass

## Comments

- `crates/web/interface/cloud.bind`, `src/cloud.rs`: objects `DavExchange`, `WebDavProtocol`, `SyncRun`, `SyncRound`, `SyncSchedule`; `DavRequest`, `DavOutcome`, `SyncRequest`, `SyncProgress` and `SyncFolder` (which holds its `dav` and `run`) are records. A request's bytes stay in the exchange or run (`takeBody`, `takeBytes`, `takeExpected`, `takeData`) and are moved out by one function that gives only `bytes`, so no second copy is made. `get` and `protocol` are reserved words: `fetch` and `dav`.
- `SyncStep` is `Send` now (`Arc<Mutex>`, `Future + Send`), as objects need.
- Nothing is left for `wasm-bindgen` to bind, and its command fails without anything, so the app loads the `web-standalone` module (`Core.ts` `WasmSource`, streaming compile); `load` is now once, as documented (a second instance left objects on dead memory). The script strips the wasm through `CARGO_PROFILE_WEB_STRIP`. Ticket 39 is left with the bench, the Dockerfile and the profile.
- Browser test `CloudBacking.browser.test.ts` (commands in `webDavCommands.ts`) runs `rclone serve webdav --allow-origin` over https with a made certificate; skipped without `rclone`.
- `make check` and `make web-test-browser` pass (Docker CGI test skipped, Docker not running).
- Review: overlapping `load`s now share the first instance too (`loaded` keeps it), tested in `web/src/bindings`. Bytes passed in are copied twice where `wasm-bindgen` copied once: filed as 44.
