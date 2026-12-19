# 02: Tasks: Window state split

Spec: .scratch/multiple-windows/spec.md
**ADRs:** ADR-0046

**What to build:** What a Window shows of Tasks moves from the shared Tasks model into the Window state: the Tasks list or Filter, the Task sheet (Tasks being edited), adding a Task and the pending Filter request. The shared Tasks model keeps Tasks, Filters, Tags and their operations. Two Window states over the same Tasks model each keep their own list and sheet. Nothing visible changes in the one window.

**Blocked by:** 01

**Status:** in-review

- [x] Unit test: two Window states over one Tasks model keep their own list or Filter and Task sheet.
- [x] Unit test: a Task added through one Window state shows in the other's list.
- [x] The Filter menu and the Command Menu act on the focused Window's Tasks list.
- [x] Due-notification taps and Done still work in the one window.
- [x] `TasksModelTests` is moved to whichever side owns each behaviour and passes; Tasks UI tests pass; `make check` passes.
