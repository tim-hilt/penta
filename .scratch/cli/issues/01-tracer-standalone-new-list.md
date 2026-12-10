# 01: Tracer: standalone `penta tasks new` and `list`

Spec: .scratch/cli/spec.md
**ADRs:** ADR-0043, ADR-0021, ADR-0025

**What to build:** A new CLI crate over `penta-tasks`, without dependencies of its own and parsing arguments by hand, with one entry point (arguments, stdin, stdout, stderr, Host → exit code) and the Host interface (Tasks folder, Sync state folder, WebDAV account). A standalone binary over it keeps its folders under `$XDG_DATA_HOME/penta`. `penta tasks new "Buy milk"` creates a Task with that Title, `penta tasks list` shows every Open Task, both as text or with `--json`.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] The crate's entry point takes arguments, stdin, stdout, stderr and a Host and returns the exit code; tested through it only, with a temporary-folder Host
- [ ] `tasks new "<Title>"` creates the Task and prints its Item ID; `--json` prints the Task object
- [ ] `tasks list` prints one line per Open Task in creation order; `--json` prints an array of Task objects
- [ ] `help`, `--help` on every subcommand and `--version` work
- [ ] Exit codes: 0 success, 1 failure, 2 usage error; errors on stderr, or `{"error": …}` on stdout with `--json`
- [ ] The standalone binary uses `$XDG_DATA_HOME/penta` (falling back to `~/.local/share/penta`) and builds with a `make` target
- [ ] The Makefile's dependency check covers the new crate
- [ ] `make check` passes
