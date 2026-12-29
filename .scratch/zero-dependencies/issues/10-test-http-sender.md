# 10: The Rust tests send HTTP without `ureq`

Spec: .scratch/zero-dependencies/spec.md
**ADRs:** ADR-0012

**What to build:** A test-only sender over `TcpStream` implements the HTTP interface. The tests of WebDAV against `rclone`, of the fake provider servers and of the CLI use it.

**Blocked by:** 09

**Status:** ready-for-agent

- [ ] It speaks HTTP/1.1 properly: `Content-Length`, chunked and until-close bodies, answers without a body, interim 1xx answers, both redirect policies, dropping `Authorization` for another host, and timeouts
- [ ] It is tested itself against a server that sends each of these, and malformed answers
- [ ] It is compiled for tests only, usable from the tests of `penta-cli` too, and a release build can't reach it; the check that production URLs are https stays covered by tests
- [ ] `rclone` serves plain HTTP on localhost; `openssl` is no longer needed, and the tests still skip without `rclone`
- [ ] Every assertion about the protocols is kept; the TLS cases move to the Swift tests of ticket 11, and are listed there
- [ ] `make check` passes
