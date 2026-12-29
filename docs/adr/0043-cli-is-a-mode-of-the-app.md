# The CLI is a mode of the app's executable and shares its Device

Builds on ADR-0001, ADR-0012 and ADR-0020.

Amended by ADR-0048: the standalone build is removed; the CLI exists only as a mode of the app.

The `penta` CLI is written once, in a Rust crate over the Contexts and `penta-cloud`. On desktop it is not a binary of its own: the app's executable runs it when its first argument is a subcommand (`tasks`, `sync`, `cloud`, `help`, `--help`, `--version`), and starts the app otherwise, as Finder, the Dock and Xcode launch it without arguments. Run from Terminal, that executable gets the app's own sandbox, container and Keychain items. So the CLI reads and writes the Device's own Context folders, Sync state and credentials, and nothing moves for it. A standalone build of the same crate exists only where no desktop app runs (Linux, headless servers). It is a Device of its own, with its data in `$XDG_DATA_HOME/penta`.

## Considered Options

- **A separate CLI binary inside the app bundle**: when run from Terminal it cannot inherit the app's sandbox, and reading the app's container prompts the user. It would need every Context folder, the Sync state and the credentials moved into a team-prefixed app group container and a shared Keychain group, plus a second executable to sign.
- **The CLI as its own Device everywhere**: simplest, but without Cloud Backing a Task made in the CLI would never reach the app on the same Mac.
- **A daemon for Sync (`sync start/stop`)**: a launchd/systemd job for little gain. A Sync runs on each command that changes something, and on `penta sync`.

## Consequences

- The executable links SwiftUI and AppKit even in CLI mode. Measured on a probe binary, that adds about 3.5 ms per run (5.8 ms vs 2.4 ms).
- The app and the CLI may run at once: a file lock lets only one of them Sync at a time, the CLI writes Task files atomically, and the app watches the Tasks folder and reloads what changed.
- Everything the CLI runs is sandboxed: JSON comes from stdin or inline, never from a path, and `$EDITOR` may not work.
- Credentials stay where the app keeps them on Apple (URL and username in the app's defaults, the password in the Keychain). The standalone build keeps them in a `0600` file.
