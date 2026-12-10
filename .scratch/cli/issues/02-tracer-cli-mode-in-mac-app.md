# 02: Tracer: CLI mode in the Mac app

Spec: .scratch/cli/spec.md
**ADRs:** ADR-0043, ADR-0001

**What to build:** The app's executable runs the CLI when its first argument is `tasks`, `sync`, `cloud`, `help`, `--help` or `--version`, before any SwiftUI starts, and exits with its code; anything else (no arguments, `-UITesting…`, Xcode's arguments) starts the app as before. Swift implements the Host (Documents' Tasks folder, the Sync state folder) as a UniFFI callback interface through the bindings. `penta tasks list` from Terminal shows the app's Tasks.

**Blocked by:** 01

**Status:** in-review

- [x] Running the app's executable with `tasks list` from Terminal prints the app's Tasks and shows no window
- [x] No subcommand, or `-UITesting…` arguments, start the app as before; existing UI tests pass
- [x] A unit test covers which arguments go to the CLI and which start the app
- [x] CLI mode's startup time is measured on the real executable and recorded in the ticket's Comments (probe: 5.8 ms with SwiftUI linked vs 2.4 ms without)
- [x] `make check` passes

## Comments

- Startup of the real executable (sandboxed, ad-hoc signed, median of 60 runs): `--version` 21.8 ms, `tasks list` 23.4 ms (Release); 26.6 / 27.0 ms (Debug). Well above the 5.8 ms probe, so most of it is the sandbox and dyld, not SwiftUI; not investigated further.
- Full `make test-ui`: all pass except `testADueDateAndTimeAreAddedAndCleared`, which fails without this change too (`.scratch/failing-due-date-add-ui-test.md`).
