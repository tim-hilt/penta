# 11: WebDAV Connects and Syncs through `URLSession`

Spec: .scratch/zero-dependencies/spec.md
**ADRs:** ADR-0012, ADR-0007

**What to build:** Tracer for the new sender: in the app on Mac, iPhone and iPad, Connecting to WebDAV and every Sync with it go through `URLSession`, bound by `uniffi` for now.

**Blocked by:** 09

**Status:** done

- [x] One sender, on an ephemeral session without cookies, cache or stored credentials, keeps the interface's promises: 10 s to connect, 30 s for the answer to begin, no limit on a whole transfer that makes progress
- [x] It blocks only its caller's thread, never needs the main thread or a running main loop, and refuses to be called on the main thread in debug builds
- [x] Bodies are spooled to a temporary file and read from there; the file goes after use, after a failure and after an abandoned read. Leftovers of a killed app are cleaned up
- [x] Certificates are judged by the system alone; App Transport Security stays on without exceptions
- [x] A redirect to another host never gets the credentials, and one to http is refused
- [x] Tested in Swift against a local server: `PROPFIND`, `MKCOL` and `MOVE`, statuses, headers, redirects, timeouts, offline, a body of several hundred MB in bounded memory, and an untrusted certificate. A certificate the Device trusts is tested on the simulator, with a test root added to its trust store (`simctl keychain add-root-cert`)
- [x] Connecting, wrong credentials, unreachable server, Sync, Disconnecting and quitting during a transfer behave as before, covered by automated tests of the app's own Cloud Backing against `rclone serve webdav` or a local server
- [x] The TLS cases the Rust WebDAV tests dropped with ticket 10 are covered: an untrusted certificate is `Unreachable` (was `a_certificate_nobody_vouches_for_is_unreachable`), and a server with a self-signed certificate that the sender is told to trust connects, syncs and stays inside its folder (was the whole `rclone` suite over https, with a 30-day `openssl` certificate valid for `serverAuth`)
- [x] `make check`, `make test` and the affected tests of `make test-ios` pass

## Comments

- Review: a request on a reused connection shows no sign of life (no TLS challenge) before its answer, so a server answering after 10 s but within 30 s was cut off. The 10 s now apply only to an origin that hasn't answered the sender yet (`aSlowAnswerOnAnOpenConnectionIsNotCutOffAtConnecting`); `TLSServer` keeps connections alive, as real servers do.
