# 02: Show the Due date in the Tags row

Spec: .scratch/due-dates/spec.md
**ADRs:** none

**What to build:** The Tags row shows the Due date right-aligned, with the Tags left-aligned on the same line. A Task with a Due date but no Tags still shows the row. Text is `Today`, `Tomorrow`, a weekday within the week, otherwise `3 Jun`, plus the time; a Due time is shown in the Device's zone. Red when overdue, green today, violet later, in light and Dark mode, with VoiceOver reading the meaning. Also in the Subtasks section of a sheet.

**Blocked by:** 01

**Status:** ready-for-agent

- [ ] Right-aligned date, left-aligned Tags, one line
- [ ] The row shows for a date without Tags
- [ ] Red, green and violet in light and Dark mode, checked with `make screenshot`
- [ ] VoiceOver reads e.g. "Due tomorrow, 14:00, overdue"
- [ ] A Due time reads in the Device's current zone
