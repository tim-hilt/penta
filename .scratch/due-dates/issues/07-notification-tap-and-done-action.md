# 07: Notification tap and Done action

Spec: .scratch/due-dates/spec.md
**ADRs:** ADR-0026, ADR-0042

**What to build:** Tapping a Due notification opens the Task's sheet. A Done action on it Closes the Task as Done with its Open Subtasks, through the core and even from the background, and Syncs as any Close.

**Blocked by:** 06

**Status:** ready-for-agent

- [ ] Tap opens the Task's sheet
- [ ] Done Closes the Task and its Open Subtasks and Syncs
- [ ] Rejecting is not offered
- [ ] Checked by hand on a Device
