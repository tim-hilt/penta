# 11: WebDAV Connects and Syncs through `URLSession`

Spec: .scratch/zero-dependencies/spec.md
**ADRs:** ADR-0012, ADR-0007

**What to build:** Tracer for the new sender: in the app on Mac, iPhone and iPad, Connecting to WebDAV and every Sync with it go through `URLSession`, bound by `uniffi` for now.

**Blocked by:** 09

**Status:** ready-for-agent

- [ ] One sender, on an ephemeral session without cookies, cache or stored credentials, keeps the interface's promises: 10 s to connect, 30 s for the answer to begin, no limit on a whole transfer that makes progress
- [ ] It blocks only its caller's thread, never needs the main thread or a running main loop, and refuses to be called on the main thread in debug builds
- [ ] Bodies are spooled to a temporary file and read from there; the file goes after use, after a failure and after an abandoned read. Leftovers of a killed app are cleaned up
- [ ] Certificates are judged by the system alone; App Transport Security stays on without exceptions
- [ ] A redirect to another host never gets the credentials, and one to http is refused
- [ ] Tested in Swift against a local server: `PROPFIND`, `MKCOL` and `MOVE`, statuses, headers, redirects, timeouts, offline, a body of several hundred MB in bounded memory, and an untrusted certificate. A certificate the Device trusts is tested on the simulator, with a test root added to its trust store (`simctl keychain add-root-cert`)
- [ ] Connecting, wrong credentials, unreachable server, Sync, Disconnecting and quitting during a transfer behave as before, covered by automated tests of the app's own Cloud Backing against `rclone serve webdav` or a local server
- [ ] `make check`, `make test` and the affected tests of `make test-ios` pass
