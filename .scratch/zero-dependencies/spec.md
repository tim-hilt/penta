# Zero dependencies: everything that ships is our own

Status: ready-for-agent
**ADRs:** ADR-0001, ADR-0007, ADR-0009, ADR-0012, ADR-0014, ADR-0016, ADR-0017, ADR-0043

## Problem Statement

The project strives for zero dependencies, but `Cargo.lock` holds 141 external crates. Seven are direct: `uniffi`, `wasm-bindgen`, `ureq`, `quick-xml`, `miniz_oxide`, `unicode-normalization` and `libc`. They cost app size (ADR-0012 measured the cloud crate at +1.1 MB, 27.5 % of the Mac executable, almost all of it `ureq`, `native-tls` and the XML parser), build time, updates to follow and code nobody here has read. Only the platforms should be depended on: the system frameworks, the browser and the Rust standard library.

## Solution

Penta behaves as before, but `Cargo.lock` lists only this workspace's crates, and `make check` keeps it so.

| Today | Replaced by |
|---|---|
| Standalone CLI | Removed; `penta` stays a mode of the Mac app |
| `libc` | Our own declarations of the few system calls used |
| `unicode-normalization` | Decomposition and combining marks in `penta-base` |
| `miniz_oxide` | Inflate in `penta-base` |
| `quick-xml` | A pull parser in `penta-base` |
| `ureq` and its TLS | `URLSession`, behind an HTTP interface the client implements |
| `uniffi`, `wasm-bindgen` | Our own bindings generator, with a Swift and a TypeScript/wasm backend |

## User Stories

### Using the app

1. As a user, I want every Context to work as before, so that I don't notice the change.
2. As a user, I want the app to be no larger or slower, and preferably smaller, so that it stays light on my Devices.
3. As a user, I want the web app's download to be no larger, so that it opens quickly.
4. As a user, I want my existing Items, Sync state and credentials to keep working, so that I need not Connect or Import again.

### Books and Search

5. As a reader, I want every EPUB that opens today to open with the same text, Table of Contents, details and cover, so that my Library stays intact.
6. As a reader, I want my Highlights, Comments and Reading Progress in EPUBs to stay where they are, so that my Markup survives.
7. As a reader, I want slightly malformed EPUBs that open today to keep opening, so that real-world Books work.
8. As a reader, I want a damaged or malicious EPUB to be refused rather than crash the app or exhaust memory, so that a bad File does no harm.
9. As a user, I want Search to ignore case and accents exactly as before, in every script, so that I find the same Items.
10. As a reader, I want Books listed in the same order, so that I find them where I expect.

### Cloud Backing

11. As a user, I want WebDAV, iCloud Drive, Google Drive and OneDrive to Connect and Sync as before, so that my Devices stay in step.
12. As a user, I want wrong credentials, an unreachable server, a non-https URL and full storage told apart as before, so that I know what to fix.
13. As a self-hoster, I want certificates from a CA my Device trusts to work, so that my own server stays usable.
14. As a user, I want untrusted certificates refused, so that my password is never sent to an impostor.
15. As a user, I want credentials sent over https only and never passed on to another host by a redirect, so that they stay private.
16. As a user with large Books, I want downloads not to be held in memory whole, so that Sync doesn't get the app killed on my iPhone.
17. As a user on a bad network, I want requests to give up after the same time as today, so that Sync doesn't hang.
18. As a user, I want Disconnecting and quitting to stay prompt during a transfer, so that networking never blocks the app.
19. As a web app user, I want Cloud Backing through `fetch` to be unchanged.

### CLI

20. As a Mac user, I want `penta` in the terminal to keep every command, its output and its JSON, so that my scripts work.
21. As a Mac user, I want `penta sync` and the Sync after each change to work in CLI mode, so that the terminal and the app agree.
22. As a reader of the README, I want no mention of the removed standalone builds, so that I don't look for them.

### Developing

23. As a developer, I want `make check` to fail when an external crate appears, so that dependencies can't creep back.
24. As a developer, I want the list of allowed crates to shrink with each step, so that progress can't be undone.
25. As a developer, I want each step to land on its own with everything working, so that I can stop or release at any point.
26. As a developer, I want to declare a binding once per surface and have the glue generated, so that I write no `unsafe` code per function.
27. As a developer, I want a declaration that doesn't match the Rust code to fail the build, so that the two can't drift.
28. As a developer, I want generator errors to name the file, line and problem, so that I can fix them quickly.
29. As a developer, I want Swift and TypeScript callers to keep today's names and types, so that app code barely changes.
30. As a developer, I want documentation comments to reach the generated Swift and TypeScript, so that the editor still shows them.
31. As a developer, I want a Rust, Swift or web build to need no `cargo install` of a bindings tool, so that a fresh checkout builds sooner.
32. As a developer, I want the Rust tests to keep testing WebDAV against a real server, so that the protocol stays proven.
33. As a developer, I want sizes and timings recorded before and after each step, so that I can see what it brought.

## Implementation Decisions

### What "zero" means

- `Cargo.lock` contains only workspace crates: no normal, build or dev dependencies.
- The Rust standard library, the system frameworks and libraries, and browser APIs are the platform, not dependencies.
- Development tools stay: TypeScript, the linter and formatter, Vitest, Playwright, Bun, XcodeGen, Docker, the golden fixture and visual parity scripts. So do the bundled fonts.
- `make lint` compares the external crates in `Cargo.lock` with an allowlist that may only shrink. It ends empty and the check becomes "none". The existing checks of what each crate depends on stay, updated.

### Standalone CLI

- The standalone binary, its make targets, archive script and README section are removed, for macOS and Linux alike. The CLI crate remains a library that the app runs (ADR-0043).
- The standalone host's folders and `0600` credentials file exist only as the tests' host.
- Code only for non-Apple native builds goes where nothing else needs it. The Rust code must still build and pass its tests on the Mac, and build for wasm.

### System calls

- The few calls used (write barrier, thread priority) are declared once, in `penta-base`, behind safe functions that `penta-books` and `penta-cloud` share. The duplicated write barrier goes.

### Unicode

- `penta-base` provides canonical decomposition (including Hangul and the canonical ordering of combining marks) and the combining mark test.
- Its compact tables are generated from the Unicode Character Database by a script in the repo and committed. The Unicode version is the one the replaced crate has, so that results don't change.

### Inflate

- `penta-base` decompresses raw DEFLATE into memory with a hard limit on the output size, as today. Any malformed input is an error, never a panic.
- There is no compressor. Tests use fixed compressed fixtures.

### XML

- One pull parser in `penta-base` serves both EPUBs and WebDAV listings. It yields start, end and empty elements, attributes, text, CDATA and references, with namespace prefixes left to the caller as far as they are today.
- It reads what the two callers need and is exactly as lenient as they are today. DTDs are skipped; external entities are never loaded and custom ones never expanded.
- Nesting and sizes are bounded, and it borrows from the input rather than copying.

### HTTP

- `penta-cloud` gets one HTTP interface, implemented by the client: it sends a request (method, URL, headers, body, whether to follow redirects) and gives back status, headers and body, or a failure. It blocks, and is called from the Sync loop's threads, never the main thread. It extends the request and answer types that the WebDAV protocol already has (ADR-0016).
- WebDAV, Google Drive, OneDrive and the OAuth sign-ins all use it. The step machine and the web app's `fetch` stay as they are.
- On Apple platforms `URLSession` implements it, once, for the app and its CLI mode. CLI mode has no running main loop, so nothing may wait for the main thread.
- A response body is spooled to a temporary file by the system and read from there, so a large Book is never in memory whole. The file is removed after use, also on failure. Upload bodies stay as they are, chunked where they are now.
- Kept from today: https only, checked in Rust and by the sender; any status is an answer; 10 s to connect and 30 s for the response to begin, without a limit on a whole transfer; the provider APIs' redirects handed back rather than followed, since download URLs refuse the API's token; WebDAV redirects as today, without passing credentials to another host.
- Certificates are judged by the system alone. No cookies, cache or stored credentials: an ephemeral session.
- Android or Linux clients would bring their own sender, as the web app does. This amends ADR-0012, which rejected `URLSession` to avoid writing HTTP per platform; the protocols stay shared and only sending is per platform.

### Bindings generator

- A small Rust tool in the workspace, without dependencies, reads interface files and writes glue. It has two backends:
  - **Swift:** `extern "C"` Rust functions, a C header with its module map, and Swift.
  - **Web:** wasm exports in Rust, and JavaScript with TypeScript declarations.
- An interface file declares functions, records, enums (with and without fields), errors, objects (constructors, methods, getters) and callback interfaces, each with its documentation. It repeats the Rust signatures; the generated Rust calls the real functions, so the compiler finds mismatches.
- `penta-bindings` and `penta-web` stay separate crates with an interface file set each, because their surfaces differ.
- Types supported are those in use: booleans, integers, floats, strings, bytes, optionals, lists, records, enums, objects and callbacks, plus typed-array views on the web. Nothing is added in advance.
- All `unsafe` memory handling is in one hand-written runtime per backend; generated code only calls it. Numbers and booleans cross directly, other values in one buffer per call.
- Objects are reference counted on the Rust side. Swift releases them in `deinit`; the web keeps today's `free()` and its finalizer fallback.
- Errors become Swift `throws` with the same error types, and JavaScript exceptions with the same messages. Callbacks can return values and throw, and on Apple platforms can be called from any thread.
- A panic ends the app, as in release builds today (ADR-0007's zero-copy path and the release profile are unchanged). Geometry keeps bypassing the generated glue through raw buffers.
- Generated Swift is internal, not public, so that what a target doesn't use is stripped and the Share extension stays small. No rewriting with `sed` afterwards.
- Generated files stay git-ignored build artefacts, made by `make core-apple` and `make web-wasm`. The web Docker image no longer downloads the `wasm-bindgen` tool.

### Order

1. Allowlist check, ADR and baseline measurements
2. Standalone CLI
3. `libc`, `unicode-normalization`, inflate and XML, independent of each other
4. HTTP and `ureq`, with the sender first bound through `uniffi`
5. The Swift backend, then one Context at a time, then `uniffi` goes
6. The web backend, then one Context at a time, then `wasm-bindgen` goes

- 5 and 6 may swap or overlap once the interface format has settled.
- Old and new bindings work side by side in one library during the migration. **This is not yet verified, above all for `wasm-bindgen`.** The first ticket of each backend proves it end to end with the accent color, the smallest surface. If they can't coexist, the app stays on the old bindings while the new ones are generated and tested outside it, and it switches over at once in the ticket that removes the old ones.

### ADRs

- A new system-wide ADR: nothing that ships has dependencies; what counts as platform; the removed standalone CLI; the HTTP interface. It amends ADR-0012, ADR-0016, ADR-0017 and ADR-0043.
- A new ADR for the generator, superseding the choice of UniFFI in ADR-0007 and of `wasm-bindgen` in ADR-0014. The zero-copy geometry path stays. Rejected: writing the bindings by hand (hundreds of `unsafe` functions), and reading annotated Rust source (needs a parser for part of Rust).

## Testing Decisions

- Tests check behaviour through public interfaces: what a parser yields, what a storage does, what a Swift or TypeScript caller sees. Generated source text is not compared with snapshots.
- **Existing seams come first.** The current tests of EPUBs, Search, WebDAV, Google Drive, OneDrive, Sync and the CLI, and the Swift and web tests, must pass unchanged in what they assert.
- **One new seam:** the HTTP interface of `penta-cloud`.
- **Comparison before removal:** ours is compared with the old crate as a dev dependency. Once equal, the crate and the comparison go in the same ticket, and fixed expected results stay.
  - Unicode: every code point, and random sequences of combining marks. Afterwards the official normalization test data, reduced to what is needed.
  - Inflate: every block type, output limits, truncation and random corruption.
  - XML: the EPUB fixtures and WebDAV answers of several servers, plus malformed, deeply nested and entity-bomb input.
- **HTTP in Rust:** a test-only sender over `TcpStream` speaks plain HTTP to `rclone serve webdav` on localhost and to the existing fake provider servers. It is compiled for tests only; production URLs must still be https. The Rust tests no longer need `openssl`.
- **HTTP in Swift:** the `URLSession` sender is tested against a local server for methods such as `PROPFIND` and `MOVE`, status codes, headers, both redirect policies, credentials not following a redirect to another host, timeouts, large bodies in bounded memory, cleaned-up temporary files, and trusted and untrusted certificates. Sending from CLI mode is tested too. The provider flows run against local fake servers. All tickets but the last are done unattended; that one collects what needs real accounts or Devices, and blocks nothing.
- **Generator:** Rust tests for parsing and error messages. A test-only interface with every supported type is round-tripped from Swift and from TypeScript: empty and large values, non-ASCII text, all optionals, errors, object lifetimes, and callbacks from other threads. The Swift tests also run once under Address Sanitizer and check that nothing leaks.
- **Prior art:** the JSON tests in `penta-base`, the fake provider servers and `rclone` tests in `penta-cloud`, `CoreBindingsTests`, `CloudBackingTests` and `CLIModeTests`, and the web app's Vitest suites.
- **Acceptance of every step:** `make check` and the affected Swift tests pass; `make bench` shows no regression; the release sizes of the Mac app, the Share extension, the iOS app and the `.wasm` with its JavaScript are recorded in the ticket and don't grow. A step that misses this is fixed before the old crate goes. The small parsers may grow the app briefly while `ureq` still links `miniz_oxide`.
- **Bindings:** a benchmark of calls with small values, long strings and large lists compares both generators before the first Context moves.

## Out of Scope

- Removing development tools, JavaScript test dependencies, GitHub Actions or Docker images
- Writing our own TLS or cryptography
- A CLI for machines without the app, and networking for Android or Linux
- Kotlin or other generator backends
- Merging `penta-bindings` and `penta-web`, or redesigning their surfaces
- Publishing any of the parsers or the generator
- New features in Cloud Backing, Books or Search

## Further Notes

- Crates left in `Cargo.lock` after each removal, in this order: `libc` 141, `miniz_oxide` 141, `quick-xml` 140, `unicode-normalization` 138, `ureq` 86, `uniffi` 11, `wasm-bindgen` 0. `miniz_oxide` stays as a dependency of `ureq` until that goes, `libc` as one of `uniffi`'s generator.
- The counts cover all platforms and features, so they are not what the app links. Many of `uniffi`'s crates are probably only for building; its share of the app's size has not been measured.
- The bindings are the largest and riskiest part: about 337 functions and 17 objects for Swift, and a similar surface for the web. Everything before them is worth having even if they are postponed.
