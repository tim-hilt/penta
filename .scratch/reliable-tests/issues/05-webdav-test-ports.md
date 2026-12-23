# 05: Each WebDAV test talks to its own server

Spec: .scratch/reliable-tests/spec.md
**ADRs:** ADR-0012

**What to build:** The WebDAV tests don't disturb each other or anything else on the machine. Two different ones failed as `Unreachable`, 2 of 160 runs. Probably another process takes the port between the test choosing it and `rclone` serving on it; this is not proven. `rclone serve --addr 127.0.0.1:0` picks a free port and names it in its start message (checked with 1.76.1).

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] `rclone` picks the port, and the test reads it from the start message, within a time limit.
- [ ] If the server doesn't start, the test fails with what `rclone` printed.
- [ ] Tests still skip without `rclone` or `openssl`.
- [ ] The WebDAV tests pass 500 runs. If they don't, the port was not the cause: find it from `rclone`'s log.
- [ ] `make check` passes.
