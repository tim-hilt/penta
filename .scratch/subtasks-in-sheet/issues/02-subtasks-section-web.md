# 02: Subtasks section on the web: list, fold, open

Spec: .scratch/subtasks-in-sheet/spec.md
**ADRs:** ADR-0018

**What to build:** In the web app's edit dialog, every Task shows the same Subtasks section as on Apple: the header with "Subtasks", the "Done/total" counter and a fold button, then the direct Subtasks drawn like list rows. Clicking a Subtask opens it on top, with its own address, the same way a Blocker opens, and Back or browser Back returns.

**Blocked by:** 01

**Status:** done

- [x] The web `TasksModel` has `subtasks(of)` from the core query, and `openBlocker` becomes `open(id)` with the same refusals as on Apple
- [x] The header, counter (hidden when there are no Subtasks) and fold button work as in 01; the section starts unfolded every time
- [x] Rows reuse the list's row rendering without the Parent marker
- [x] Opening a Subtask pushes its Task address; Back and browser Back return to the Parent as last saved, and the empty-Title rules match Blockers
- [x] Vitest tests for `subtasks(of)` and `open`; checked by eye with the playwright-cli skill
