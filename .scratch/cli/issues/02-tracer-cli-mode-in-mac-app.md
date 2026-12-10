# 02: Tracer: CLI mode in the Mac app

Spec: .scratch/cli/spec.md
**ADRs:** ADR-0043, ADR-0001

**What to build:** The app's executable runs the CLI when its first argument is `tasks`, `sync`, `cloud`, `help`, `--help` or `--version`, before any SwiftUI starts, and exits with its code; anything else (no arguments, `-UITesting…`, Xcode's arguments) starts the app as before. Swift implements the Host (Documents' Tasks folder, the Sync state folder) as a UniFFI callback interface through the bindings. `penta tasks list` from Terminal shows the app's Tasks.

**Blocked by:** 01

**Status:** ready-for-agent

- [ ] Running the app's executable with `tasks list` from Terminal prints the app's Tasks and shows no window
- [ ] No subcommand, or `-UITesting…` arguments, start the app as before; existing UI tests pass
- [ ] A unit test covers which arguments go to the CLI and which start the app
- [ ] CLI mode's startup time is measured on the real executable and recorded in the ticket's Comments (probe: 5.8 ms with SwiftUI linked vs 2.4 ms without)
- [ ] `make check` passes
