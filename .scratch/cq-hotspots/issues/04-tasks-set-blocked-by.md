# 04: Setting Blocked by is one write, all or nothing

Spec: .scratch/cq-hotspots/spec.md
**ADRs:** ADR-0014, ADR-0021

**What to build:** Point 2, Blocked by; `.scratch/exact-item-edits/spec.md` is authoritative. The Tasks store sets a Task's Blocked by to exactly the Tasks given, in one write. It refuses the whole change if one Blocker isn't allowed (itself, its Parent, its Subtask, a loop), and drops entries pointing at Tasks that no longer exist, as today. Both bindings expose it, and both lose per-Blocker add and remove. Both client models' `setBlockedBy` pass the ids straight through.

**Blocked by:** 03

**Status:** ready-for-agent

- [ ] Store tests (test first): set replaces in one write; one refused Blocker saves nothing; missing Tasks are dropped
- [ ] Neither client model compares saved and wanted Blockers any more
- [ ] `TasksModelTests`, `TasksModel.test.ts` and the Blocked by UI tests pass
- [ ] `make check` passes
