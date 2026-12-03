# 14: Tasks launch fixture as a table

Spec: .scratch/cq-hotspots/spec.md
**ADRs:** none

**What to build:** Point 5. The Tasks UI-test launch setup becomes a table from launch argument to sample setup (Filters, sample Tasks, which screen opens). Adding a UI-test scenario is then one row. Normal launches are untouched.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] Every `-UITesting…` Tasks argument used today opens the same state as before
- [ ] `TasksUITests` pass; `make screenshot SCREEN=tasks` and `SCREEN=task` look as before
- [ ] `make check` passes
