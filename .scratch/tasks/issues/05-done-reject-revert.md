# 05: Done, Reject and Revert

Spec: .scratch/tasks/spec.md
**ADRs:** ADR-0021, ADR-0022

**What to build:** Tapping or clicking a row's circle marks the Task Done: the circle fills with an inner dot inset from its ring, and the row stays in place until the toast goes away, then leaves the list. "Reject" in the context menu marks the Task Rejected and removes the row at once. Either way a toast names the Task and offers Revert, which brings it back exactly as it was; tapping a filled circle again while its toast shows Reverts too. Nothing is saved until the toast goes away (about 5 s), the next Close happens, or the app goes to the background, so a Reverted Close leaves no trace in the file, the History or on other Devices.

**Blocked by:** 04

**Status:** done

- [x] The store Closes a Task as Done or Rejected as a pending change; listing shows a pending Done Task marked Done in place and leaves a pending Rejected Task out (tested)
- [x] Revert drops the pending change; files and History are untouched (tested)
- [x] Commit writes `state` and appends `done` or `rejected` to History; a new Close commits the previous one first (tested)
- [x] The store has no delete operation
- [x] Apple: the circle fills on tap, the toast shows with Revert, tapping the filled circle Reverts, and a pending Close is committed when the app goes to the background
- [x] Closed top-level Tasks no longer appear in either list
