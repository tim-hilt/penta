# 27: Cloud Backing uses our Swift bindings

Spec: .scratch/zero-dependencies/spec.md
**ADRs:** ADR-0007, ADR-0012

**What to build:** Connecting, signing in and Sync go through the generated bindings, including the `URLSession` sender.

**Blocked by:** 14, 18

**Status:** ready-for-agent

- [ ] Sign-ins, Sync, their observers, the iCloud Drive downloader and the HTTP sender move; the `uniffi` declarations and mirrors are gone
- [ ] The CLI host's `send` takes and gives the transport's own types: `CliRequest`, `CliAnswer`, `CliHeader`, `CliSendError`, `HttpTransport.send(forCLI:)` in `CLIMode.swift` and `HostTransport` in `cli.rs` (ticket 18) are gone
- [ ] Callbacks from the Sync loop's threads and stopping Sync while one runs are tested; neither can deadlock
- [ ] All Cloud Providers behave as before; WebDAV is tested through the app's own Cloud Backing against `rclone serve webdav` or a local server
- [ ] `make bench` shows no regression; `make sizes` is recorded under Comments; it may grow only by what two binding runtimes side by side cost, which is noted and gone by ticket 28
- [ ] `make check`, `make test` and the affected tests of `make test-ios` pass
