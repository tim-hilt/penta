# 27: Cloud Backing uses our Swift bindings

Spec: .scratch/zero-dependencies/spec.md
**ADRs:** ADR-0007, ADR-0012

**What to build:** Connecting, signing in and Sync go through the generated bindings, including the `URLSession` sender.

**Blocked by:** 14, 18

**Status:** in-review

- [x] Sign-ins, Sync, their observers, the iCloud Drive downloader and the HTTP sender move; the `uniffi` declarations and mirrors are gone
- [x] The CLI host's `send` takes and gives the transport's own types: `CliRequest`, `CliAnswer`, `CliHeader`, `CliSendError`, `HttpTransport.send(forCLI:)` in `CLIMode.swift` and `HostTransport` in `cli.rs` (ticket 18) are gone
- [x] Callbacks from the Sync loop's threads and stopping Sync while one runs are tested; neither can deadlock
- [x] All Cloud Providers behave as before; WebDAV is tested through the app's own Cloud Backing against `rclone serve webdav` or a local server
- [x] `make bench` shows no regression; `make sizes` is recorded under Comments; it may grow only by what two binding runtimes side by side cost, which is noted and gone by ticket 28
- [x] `make check`, `make test` and the affected tests of `make test-ios` pass

## Comments

- Cloud Backing is on the generator (`interface/cloud.bind`): sign-ins, `CloudSync`, `HttpTransport`, the observers and `Downloader`. `uniffi` declares nothing any more (only its scaffolding is left, for ticket 28); the mirrors of `SyncContext`, `SyncStatus` and the accounts are gone: they are the core's `folders::Context`, `Status` and the sign-ins' `Account`. Swift's error cases are now lower camel case (`.wrongCredentials`), and `URLSessionSender.send` is `throws(TransportError)`.
- The CLI host's `send` takes and gives `TransportRequest` and `TransportAnswer`; `Cli*` types, `send(forCLI:)` and `HostTransport` are gone (`HostSender` in `cli.rs` shares `send_with` with `TransportSender`).
- Deadlock: dropping a `SyncLoop` from within its own observer's callback joined its own thread (a panic); it now skips the join (test in `sync_loop.rs`). `cloud.rs` tests that the observer is called from the loop's thread and that stopping Sync from another thread waits for a running call and returns once it does.
- `make bench` shows no regression (Book Search 65.3 ms, library of 500 EPUBs 17.0 ms, command menu 77.3 ms; `make bindings-bench` as before).
- `make sizes`, against ticket 26: Mac executable 6,328,744 (−85,040), Mac Share extension 1,111,080 (−68,224), iOS executable 6,307,776 (−84,544), iOS Share extension 1,107,664 (−67,840), iOS `.ipa` 3,808,166 (−68,351), web `.wasm` 1,671,785 (±0), JavaScript 396,928 (±0). Both runtimes still sit side by side until ticket 28.
- Tests: `make check` (web CGI test skipped, Docker not running) and `make test` pass (WebDAV against `rclone serve webdav` through the app's own Cloud Backing). On the iOS simulator the Cloud Backing, provider Sync, WebDAV Sync, CLI Sync and URLSession sender tests pass.
