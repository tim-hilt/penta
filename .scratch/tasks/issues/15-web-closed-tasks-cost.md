# 15: Web: Closed Tasks cost nothing

Spec: .scratch/tasks/spec.md
**ADRs:** ADR-0014, ADR-0021

**What to build:** User story 80 on the web. `TaskFiles` reads every Task file from OPFS into `MemoryFiles` at launch, and again on each reload (a Sync step that changed Task files, another tab's save), and holds them all in memory, Closed ones included. The store runs without a Device cache there (`open_in(…, None)`). Launch and reload should read only changed files and hold only Open Tasks, as on Apple (issue 10).

**Blocked by:** 14

**Status:** wontfix

- [ ] Launch over an unchanged Tasks folder reads no Closed Task file
- [ ] Closed Tasks are not held in memory after launch

## Comments

Moot: Closing Deletes the file (ADR-0026) and the Device cache is gone (lists-and-sort issue 04), so no Closed Task is kept.
