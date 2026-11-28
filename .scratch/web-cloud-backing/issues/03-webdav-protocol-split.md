# 03: The WebDAV protocol split from sending

Spec: .scratch/web-cloud-backing/spec.md
**ADRs:** ADR-0016, ADR-0012

**Blocked by:** 01

**Status:** in-review

**What to build:** The WebDAV storage is the protocol plus a sender. The protocol says which request to send (method, URL, headers, body) for connect (https check, folder existence, creating `ExcalidrawNative`), list, get, put (to `.incoming`, creating it when missing, then `MOVE`) and delete, and turns each answer (status, body) into the result or error: rejected credentials as access lost, no space as full, a `PROPFIND` listing parsed into blobs with markers, the typed `ConnectError`s. The native WebDAV storage becomes the protocol plus ureq and behaves as before. The protocol lives outside the `native` feature.

- [x] Protocol functions for connect, list, get, put and delete, independent of how requests are sent
- [x] The native WebDAV storage runs on the protocol; its rclone tests and the listing parser tests pass unchanged
- [x] The protocol (with quick-xml) builds without `native` for `wasm32-unknown-unknown`
