# 01: Blocker candidates exclude loops

Spec: .scratch/task-blocker-navigation/spec.md
**ADRs:** ADR-0001, ADR-0014

**What to build:** On Apple and the web, "Add Blocked by" only offers Tasks that wouldn't make Tasks wait on each other, so choosing one is never refused and the hint "That would make Tasks wait on each other." goes away. The menu is gone when nothing can be added. The Tasks store in the Rust core answers which Tasks a Task could be Blocked by, and both clients' models ask it instead of filtering on their own.

**Blocked by:** None (can start immediately)

**Status:** done

- [x] The Tasks store has a query for the Tasks a Task could be Blocked by: Open Tasks of both lists, not the Task itself, its Parent, its Subtasks, a current Blocker, or one that would close a loop
- [x] The loop check is the one `addBlocker` already uses, so both always agree; `addBlocker` still refuses with its typed errors
- [x] Rust tests beside the existing Blocked by tests: a direct and a longer loop are left out, as are self, Parent, Subtasks, current Blockers and Closed Tasks; Open Tasks of both lists are offered
- [x] Exposed through the Apple bindings and the wasm bindings
- [x] `blockerCandidates` in the Swift and TypeScript TasksModel use it; model tests cover a loop candidate being left out
- [x] The cycle hint is removed from the Apple sheet and the web dialog
- [x] `make check` passes
