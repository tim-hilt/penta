# 04: Web: Connect and Disconnect WebDAV in Settings

Spec: .scratch/web-cloud-backing/spec.md
**ADRs:** ADR-0016, ADR-0014

**Blocked by:** 03

**Status:** in-review

**What to build:** In the web app's Settings (the Gallery's gear) a Cloud Backing section above Appearance lets the user Connect a WebDAV server with Server URL (hint `https://example.com/dav`), Username and Password. Failures read as in the native app; the unreachable one adds "or the server doesn't allow this site (CORS)". Once Connected it shows WebDAV, the server and Disconnect. The connection is kept in the site's storage and restored on reload; Disconnect forgets it. No Sync yet.

- [x] The web bindings expose the WebDAV protocol (requests for an operation, interpretation of answers, connect checks with typed failures)
- [x] A web Cloud Backing module with Connect and Disconnect, taking `fetch` as a dependency; every request carries `Authorization: Basic`, so the browser's own prompt never appears; a throwing `fetch` is reported as unreachable
- [x] An in-memory WebDAV server for tests behind a replaced `fetch` (PROPFIND, GET, PUT, MKCOL, MOVE, DELETE, ETags, Basic auth, switches for wrong credentials, 507 and network failure)
- [x] Vitest (Node, real wasm): Connect succeeds and creates `ExcalidrawNative`; http URL, wrong credentials, not WebDAV and unreachable fail with their messages; the connection survives a restart of the module; Disconnect forgets it
- [x] Settings section for Disconnected and Connected states, checked by eye with the Chrome DevTools MCP at phone and desktop widths
