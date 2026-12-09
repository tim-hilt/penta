# 06: Notify on the Due date

Spec: .scratch/due-dates/spec.md
**ADRs:** ADR-0042

**What to build:** A pure function in the core from the Open Tasks, the current instant and the Device's zone to the notifications to register: a stable id per Task, the moment (9:00 local for a date alone, the Due time otherwise), the Title and the Task's id. Past moments are left out and the soonest 64 kept; Subtasks and Blocked Tasks plan on their own dates. Apple Devices register it as local notifications after launch, after every Sync or local change, and on a zone or significant-time change, replacing what was registered. Permission is asked the first time a Due date is set, never at launch; if refused, Settings shows a line pointing to system settings.

**Blocked by:** 01

**Status:** ready-for-agent

- [ ] A date alone notifies at 9:00 local; a Due time at its moment; the Title only is shown
- [ ] A zone change re-times a date alone, never a Due time
- [ ] Clearing the date, Closing or Deleting cancels; changing it replaces
- [ ] Nothing is sent for a moment already past; only the soonest 64 are registered
- [ ] Permission asked on the first Due date; a refusal leaves Queries and Sort working and shows the Settings line
- [ ] Plan rules tested in the core; the scheduling checked by hand on a Device
