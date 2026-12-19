# 08: One Window per Item

Spec: .scratch/multiple-windows/spec.md
**ADRs:** ADR-0046

**What to build:** Each Item can be open in at most one Window, whether it is a Task, Note, Drawing, Bookmark or Book. An app-wide record knows which Window has which Item open, keyed by Context and Item ID. Every way of opening an Item inside a Window goes through `AppLinks`, which consults the record: tapping a row, the Command Menu, and Links between Items. If the Item is open in another Window, that Window comes to the front and the current one stays as it was. Closing the Item, or the Window it is open in, frees it.

**Blocked by:** 07

**Status:** in-review

- [x] Unit test: opening an Item in Window A, then in Window B, answers "open in A", and B is unchanged.
- [x] Unit test: after A closes the Item, or A itself closes, B opens it.
- [x] Unit test: the rule holds for each Context's Items.
- [ ] Mac UI test: open the same Note in two Windows; the first Window comes to the front and the second still shows its list.
- [x] `CommandRunnerTests` and the existing UI tests pass; `make check` passes.

Review: the Mac UI test builds (`pentaUITests` now compiles for macOS) but did not run here: XCUITest saw no windows of the app in this session. Run it on a Mac before closing this issue.
