# 01: Flat Tasks list with Parent and Subtask markers

Spec: .scratch/navigation-overhaul/spec.md
**ADRs:** ADR-0020, ADR-0021

**What to build:** Both lists show every Open Task at full width, with no collapse chevron, indentation or collapsing, so the circle sits at the list's normal leading margin. In the line with the Tags, a Parent shows a Subtask symbol and "Done/total" over its direct Subtasks (Open and Done, not Rejected), and a Subtask shows an arrow and its direct Parent's Title, faded and truncated. A Task that is both shows both. Closed Tasks, Subtasks included, leave the list once the Close is committed; a pending Done stays in place as today. Rows keep today's tree order for now. Works in the store, both bindings, the Apple app and the web app.

**Blocked by:** None (can start immediately)

**Status:** done

- [x] Listing returns a flat sequence per list with each row's Parent Item ID and Title and its Subtasks' Done and total counts; depth goes (tested through the store)
- [x] The counts come from the Device cache, without reading Closed Task files (tested)
- [x] Closed Subtasks are not listed; a pending Done is (tested)
- [x] Apple and web rows: no chevron, no indentation, collapsing state removed from both models; markers shown before the Tags
- [x] `TasksModelTests` and `TasksModel.test.ts` cover the markers
- [x] `make screenshot DEVICE=iphone` shows the circles at the leading margin, in light and Dark mode (Dark via the launch argument `-appearance dark`)
