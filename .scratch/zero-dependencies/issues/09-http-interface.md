# 09: Cloud Providers send through one HTTP interface

Spec: .scratch/zero-dependencies/spec.md
**ADRs:** ADR-0012, ADR-0016

**What to build:** Prefactoring: WebDAV, Google Drive, OneDrive and the sign-ins send requests through one interface of `penta-cloud`. `ureq` is its only implementation for now, and appears nowhere else.

**Blocked by:** 01

**Status:** in-review

- [x] A request has method, URL, headers, body, and whether redirects are followed; an answer has status, headers and a body to read. The types the WebDAV protocol already has are extended, not duplicated
- [x] The body is read as a stream, so a large Book is never in memory whole
- [x] https is enforced in one place, whatever the sender; only tests can lift it
- [x] Failures keep the difference between unreachable and everything else, so that `ConnectError` and the Sync status stay the same
- [x] Timeouts, redirects per provider and `Authorization` handling are part of the interface's documentation, since every sender must keep them
- [x] Senders are passed in where storages are made, not kept in a global
- [x] The web app's build and its `fetch` sending are unchanged
- [x] All existing tests pass with unchanged assertions; `make check` passes
