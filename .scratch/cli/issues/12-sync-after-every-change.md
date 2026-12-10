# 12: Sync after every change

Spec: .scratch/cli/spec.md
**ADRs:** ADR-0043

**What to build:** When Connected, `new`, `edit`, `done` and `reject` Sync after saving, so other Devices see the change without `penta sync`. A busy or failed Sync keeps the change and is reported.

**Blocked by:** 06, 07, 09, 11

**Status:** ready-for-agent

- [ ] Each changing command Syncs after saving when Connected, and doesn't try when not
- [ ] A busy or failed Sync keeps the change, reports it on stderr (or in the JSON) and exits 1
- [ ] Read-only commands never Sync
- [ ] `make check` passes
