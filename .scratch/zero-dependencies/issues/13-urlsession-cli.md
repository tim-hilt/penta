# 13: `penta` Syncs through `URLSession`

Spec: .scratch/zero-dependencies/spec.md
**ADRs:** ADR-0043, ADR-0012

**What to build:** `penta sync`, `penta cloud connect` and the Sync after each change use the app's sender in CLI mode, where no main loop runs.

**Blocked by:** 03, 11

**Status:** ready-for-agent

- [ ] The sender is handed in by the app like the rest of the CLI's host; there is no second one
- [ ] Connect, Sync, the Sync after a change, wrong credentials and an unreachable server give the same output, JSON and exit codes as before
- [ ] Interrupting with Ctrl-C ends at once and leaves no temporary files that the next run doesn't clean up
- [ ] A command that doesn't Sync doesn't create a session; its run time is measured before and after and noted
- [ ] Tested through the app's executable, as `CLIModeTests` does
- [ ] `make check`, `make test` and the affected tests of `make test-ios` pass
