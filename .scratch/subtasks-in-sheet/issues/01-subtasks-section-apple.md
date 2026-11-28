# 01: Subtasks section on Apple: list, fold, open

Spec: .scratch/subtasks-in-sheet/spec.md
**ADRs:** ADR-0001, ADR-0014, ADR-0021

**What to build:** On Apple devices, every Task's edit sheet shows a Subtasks section below its fields. It lists the Task's direct Subtasks, drawn like list rows, under a header with "Subtasks", a "Done/total" counter and a fold chevron. Tapping a Subtask opens its sheet on top, the same way a Blocker opens, and Back returns. The Tasks store in the Rust core answers which Subtasks a Task has, and both bindings expose it.

**Blocked by:** None (can start immediately)

**Status:** done

- [x] The Tasks store has a query for a Task's direct Subtasks: Open or pending Done, never Rejected, in list order, as Rows with the same markers as `rows`; it works for a Task in either list
- [x] The query is exposed in the Apple bindings and the wasm bindings
- [x] The Apple `TasksModel` has `subtasks(of:)`
- [x] `openBlocker(id)` becomes `open(id)`: it pushes any Open Task onto the stack, keeps the same refusals (empty Title on top, Closed or unknown Task) and never changes `planning`; the call that opens a Task from a link or address keeps its own name
- [x] The header shows "Subtasks", plus the "Done/total" counter when the Task has Subtasks; it counts like the list's Parent marker
- [x] The chevron folds and unfolds the section, which starts unfolded every time a sheet opens; nothing about the fold is saved
- [x] Rows reuse the list's row view (circle, Title, Description, Tags, the "Done/total" marker, the Blocked lock) without the Parent-Title marker
- [x] Tapping a row pushes the Subtask's form, to any depth and mixed with Blockers; Back shows the Parent as last saved; no row opens while the Title on top is empty
- [x] Rust tests for the query and Swift Testing tests for `subtasks(of:)` and `open`; layout checked with `make screenshot`
