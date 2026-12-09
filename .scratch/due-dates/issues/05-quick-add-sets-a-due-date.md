# 05: Quick Add sets a Due date

Spec: .scratch/due-dates/spec.md
**ADRs:** ADR-0014, ADR-0017

**What to build:** Quick Add recognises `today`/`tod`, `tomorrow`/`tom`, `mon`–`sun` (next occurrence, never today) and ISO `YYYY-MM-DD` as Due date Shortcuts, and `HH:mm` as a Due time only beside a day or date Shortcut. Lowercase whole words only, the last day and the last time win, Ignore works as for Priority, and highlights carry VoiceOver meaning and an Ignore action. The state reports the day and time it would apply, and the Title leaves them out. It takes the current day and zone. Works in New Task, New Subtask and the edit sheet on Apple, writing the Due date in the same write as Title, Priority and Tags.

**Blocked by:** 01

**Status:** ready-for-agent

- [ ] `Call mom tom 14:00` gives Title "Call mom", due tomorrow at 14:00; `14:00 tom` the same
- [ ] A lone `14:00`, `Today`, `tomato` and `2025-13-45` stay plain
- [ ] `mon` on a Monday is next week's; `today` is today
- [ ] The last day and the last time win; losers stay in the Title
- [ ] Ignore clears a Due Shortcut; editing inside it re-reads it
- [ ] Positions stay in UTF-16 after an emoji
- [ ] Works in New Task, New Subtask and the edit sheet
