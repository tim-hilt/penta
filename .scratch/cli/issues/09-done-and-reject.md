# 09: `done` and `reject`

Spec: .scratch/cli/spec.md
**ADRs:** ADR-0026

**What to build:** `penta tasks done <id>` Closes a Task as Done, `penta tasks reject <id>` as Rejected, at once and without a Revert window, together with its Open Subtasks, and prints every Task it Closed.

**Blocked by:** 04

**Status:** ready-for-agent

- [ ] `done` and `reject` Delete the Task's file and those of its Open Subtasks at once
- [ ] They print every Task Closed, as text or as a JSON array
- [ ] A Task Blocked by the Closed one is no longer Blocked
- [ ] An unknown or ambiguous id changes nothing
- [ ] `make check` passes
