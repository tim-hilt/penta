# 13: `penta` Syncs through `URLSession`

Spec: .scratch/zero-dependencies/spec.md
**ADRs:** ADR-0043, ADR-0012

**What to build:** `penta sync`, `penta cloud connect` and the Sync after each change use the app's sender in CLI mode, where no main loop runs.

**Blocked by:** 03, 11

**Status:** in-review

- [x] The sender is handed in by the app like the rest of the CLI's host; there is no second one
- [x] Connect, Sync, the Sync after a change, wrong credentials and an unreachable server give the same output, JSON and exit codes as before
- [x] Interrupting with Ctrl-C ends at once and leaves no temporary files that the next run doesn't clean up
    - CLI mode ends on SIGINT after deleting the spool files of transfers in flight; a killed process leaves at most files that the next run removes after an hour.
- [x] A command that doesn't Sync doesn't create a session; its run time is measured before and after and noted
    - `penta tasks list`, median of 15 runs of the Debug build: 27 ms before, 27 ms after.
- [x] Tested through the app's executable, as `CLIModeTests` does
- [x] `make check`, `make test` and the affected tests of `make test-ios` pass
