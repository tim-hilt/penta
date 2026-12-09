# Due Dates: Optional Due date and time on a Task, with a Notification

Status: ready-for-agent
**ADRs:** ADR-0014, ADR-0017, ADR-0021, ADR-0025, ADR-0026, ADR-0042

## Problem Statement

A Task has no date. The user keeps "relevant later" Tasks apart with a `@backlog` Tag, and has no way to be told that something has become relevant. In Todoist the *Today* page, with every Task due today or overdue across all projects, was the overview they kept coming back to. Penta has Filters and Group by (`@work`, `@private`), but nothing to put a day on a Task or to match one.

## Solution

A Task gets an optional **Due date**, with an optional **Due time**. A Task with a Due date notifies on native Devices: at the Due time, or at 9:00 for a date alone. The date is set by hand in the Task sheet or in Quick Add (`call mom tom 14:00`). Queries match on `due`, Filters Sort by it, and the Task row shows it, so that `(due<=today | !due) & !@backlog`, grouped by `@work` and `@private`, is the Todoist *Today* overview. `@backlog` stays the user's own Tag. Everything but the notification works on the web.

## User Stories

### Setting a Due date

1. As a user, I want to give a Task a Due date, so that I know the day it becomes relevant.
2. As a user, I want to add a Due time to a Due date, so that something can be due at a specific moment.
3. As a user, I want a Due date to stay optional, so that Tasks without one behave as before.
4. As a user, I want a Due time not to exist without a Due date, so that there is never a time with no day.
5. As a user, I want to clear a Due date, which also clears its Due time, so that I can take a Task back out of the calendar.
6. As a user, I want to set the Due date in the Task sheet with a native date picker, so that I can pick a day without typing.
7. As a user, I want a Time toggle in the sheet that adds a time picker, so that the date alone stays the simple case.
8. As a phone user, I want the same Due row in the properties sheet, so that I can set it from the iPhone as I can on the Mac.
9. As a user, I want a Due date I set on one Device on all my Devices, so that it works everywhere.
10. As a user, I want two offline edits of a Due date to resolve to the later edit, with the date and time kept together, so that I never get a date from one Device and a time from another.
11. As a user, I want the Due date written into the Task's file as one more optional front-matter key, so that old Tasks stay valid and no migration is needed.
12. As a user, I want a client that doesn't know the key to keep it intact, so that an older Device never loses a Due date.

### Quick Add

13. As a user, I want `today` or `tod` in a Title to set the Due date to today, so that I can type it in one line.
14. As a user, I want `tomorrow` or `tom` to set it to tomorrow, so that the common day is short to type.
15. As a user, I want `mon` to `sun` to set the next such weekday, so that "Friday" needs no picker.
16. As a user, I want a weekday word typed on that weekday to mean next week's, never today, so that `mon` on a Monday is a week away (`today` is today).
17. As a user, I want an ISO date like `2025-06-03` to set that day, so that I can name a far-off day exactly.
18. As a user, I want `14:00` beside a day word or date to set the Due time, in either order, so that `tom 14:00` and `14:00 tom` do the same.
19. As a user, I want a lone `14:00` to stay in the Title, so that "Meet at 14:00" is not changed behind my back.
20. As a user, I want only lowercase to count, so that "Today show" and "Tom" stay plain.
21. As a user, I want only whole words to count, so that `tomato` and `today's` stay plain.
22. As a user, I want the last day or date in a Title to win, and the last time, with the others staying in the Title, so that a correction at the end of the line works.
23. As a user, I want to tap a highlighted date or time to Ignore it, so that "move to tom" can stay literal.
24. As a user, I want date and time Shortcuts highlighted like Priority and Tag Shortcuts, with VoiceOver reading their meaning ("tom, Due tomorrow") and an Ignore action, so that they behave the same.
25. As a user, I want date Shortcuts in New Task, New Subtask and the edit sheet, so that Quick Add works everywhere it already does.
26. As a user, I want a date Shortcut in the edit sheet to replace the Due date when committed, so that I can reschedule from the Title.
27. As a user, I want `2025-13-45` and other impossible dates to stay plain text, so that no wrong day is set.
28. As a user, I want a date or time in the past (for example an ISO date last year) accepted as typed, so that the overview shows it as overdue.

### Seeing it

29. As a user, I want the Due date in the same row as the Tags, right-aligned, with the Tags left-aligned, so that the row stays one line.
30. As a user, I want a Task with a Due date but no Tags to still show the row, so that its date is never hidden.
31. As a user, I want the date shown as `Today`, `Tomorrow`, a weekday within the week, or `3 Jun`, plus the time if there is one, so that it reads at a glance.
32. As a user, I want an overdue date in red, today's in green and a later one in violet, so that I see urgency without a badge.
33. As a user, I want the colours to look right in light and Dark mode, so that they read well in both.
34. As a user, I want the same row in the Subtasks section of a sheet, so that a Subtask's date shows there too.
35. As a VoiceOver user, I want the date read with its meaning ("Due tomorrow, 14:00, overdue"), so that colour is not the only signal.
36. As a user, I want a Due time shown in the Device's current zone, so that 14:00 in Berlin reads 08:00 in New York.

### Queries, Sort and Filters

37. As a user, I want `due<=today` to match Tasks due today or overdue, so that my overview collects what is relevant now.
38. As a user, I want `due>today`, `due<today` and `due>=today` to match likewise, so that I can ask for later or only overdue.
39. As a user, I want `due=2025-06-03` or `due=tomorrow` to match one day, so that I can look at a single day.
40. As a user, I want `!due` to match Tasks with no Due date, so that undated Tasks can be in or out of an overview.
41. As a user, I want `due` to combine with Tags, `&`, `|`, `!` and parentheses, so that `(due<=today | !due) & !@backlog` works.
42. As a user, I want `@due` to stay an ordinary Tag, so that nobody's Tag breaks.
43. As a user, I want comparisons by local calendar day, so that a Task due at 17:00 is in today's overview from the morning, and one due 23:30 in Berlin is the next day in Tokyo.
44. As a user, I want a Filter on dates to update when the day changes, so that yesterday's overview is today's without my touching it.
45. As a user, I want Due date as a Sort key, ascending or descending, with undated Tasks last, so that the soonest comes first.
46. As a user, I want Tasks with the same date, or none, to keep their Manual order within the Sort, as with Priority, so that Sort never scrambles my own order.
47. As a user, I want a Query with a bad date (`due<=2025-99-01`, `due<=soon`) refused like any bad Query, so that I see my mistake.
48. As a user, I want the Filters list counts to include Due date Queries, so that my overview shows how many Tasks are relevant.
49. As a user, I want to group my date-based overview by `@work` and `@private`, so that I get the Todoist *Today* page I miss.

### Notifications

50. As a user, I want a notification at 9:00 on the Due date of a Task with a date alone, so that I'm told it became relevant.
51. As a user, I want a notification at the Due time of a Task with one, so that I'm told at the moment.
52. As a user, I want 9:00 to be a fixed time, not a Setting, so that there is nothing to configure.
53. As a user, I want a Due date alone to notify at 9:00 in the zone the Device is in when the day starts, so that travelling doesn't send it at a strange hour.
54. As a user, I want a Due time to notify at that same moment wherever I am, so that 14:00 Berlin comes at 08:00 in New York.
55. As a user, I want the zone change to re-time my notifications, so that they hold after I fly.
56. As a user, I want every Task with a Due date to notify, so that there is nothing to switch on.
57. As a user, I want a notification for a moment already past when it was set to be never sent, so that setting today's date at 10:30 stays silent.
58. As a user, I want Closing a Task, Deleting it or clearing its Due date to cancel its notification, so that I'm never told about a finished Task.
59. As a user, I want changing a Due date to replace its notification, so that I'm told only at the new moment.
60. As a user, I want a notification from a Task I created or changed on another Device after it Syncs, so that all Devices notify.
61. As a user, I want a Device that hasn't Synced yet to stay silent until it does, so that I understand why (ADR-0042).
62. As a user, I want the notification to show the Task's Title only, so that the time (already part of a notification) isn't repeated.
63. As a user, I want tapping the notification to open the Task's sheet, so that I can act on it.
64. As a user, I want a Done action on the notification, so that I can finish the Task without opening the app.
65. As a user, I want Done from a notification to Close the Task as Done, with its Open Subtasks, as ticking it off in the app does, so that it behaves the same.
66. As a user, I want a Subtask or Blocked Task to notify on its own date, so that nothing is held back and a Parent's date is not passed down.
67. As a user, I want to be asked for permission the first time I set a Due date, never at launch, so that the prompt comes with a reason.
68. As a user, I want Due dates to keep working in Queries and Sort if I decline, with a line in Settings pointing to system settings, so that I can change my mind.
69. As a web user, I want to set, see, query and sort by Due dates, so that the same Tasks work in the browser, knowing it won't notify.

## Implementation Decisions

- **Terms** (Tasks glossary): Due date, Due time, Shortcut, Sort, Query. The Task entry lists the Due date.
- **Penta-tasks owns the Due date model**, over `penta-base`'s shared pieces (ADR-0017). A Due date is a calendar day with an optional time of day. A Due time is a moment in time, kept with the UTC offset it was set in. It is shown in the Device's current zone and compared by that zone's day. A date alone is a floating calendar day.
- **File format** (ADR-0021): an optional front-matter key holding the date, or the date and time with offset. Files without it stay valid. A reader that finds a key it doesn't know writes it back unchanged. The Due date is one value for merging, so on conflict the later write wins, and clearing is a write, as with Priority.
- **History** (ADR-0022): changing the Due date is an `updated` entry like any property change.
- **Closing deletes** (ADR-0026): a Closed Task has no Due date left, so nothing to cancel in the file.
- **Core takes "now" and the zone as input**, never reading the clock itself, so every date rule is testable. The clients pass the current instant and zone.
- **Query**: `due` is a keyword beside Tags with operators `<`, `<=`, `=`, `>=`, `>` against `today`, `tomorrow` or an ISO date, and `!due` for no date. `@due` stays a Tag. Comparison is by local calendar day. A bad date is a Query error like any other. Because "today" moves, a Filter's matches depend on the current day, which the clients pass in when they list.
- **Sort**: Due date joins Priority as a Sort key (ADR-0025's Filters), undated Tasks last in both directions, ties in Manual order, and Subtasks of one Parent keep their Subtask order.
- **Quick Add** extends the existing module in `penta-tasks`:
  - Day shortcuts: `today`/`tod`, `tomorrow`/`tom`, `mon` to `sun` (next occurrence, never today), and ISO `YYYY-MM-DD` (a real date only).
  - Time shortcut: `HH:mm`, 24 hours, valid only when a day shortcut is also highlighted; with none it stays plain.
  - Whole lowercase words only. The last day and the last time win, losing ones stay in the Title. Ignore works as for Priority. The state reports the day (or none) and time (or none) it would apply, and the Title leaves them out.
  - It takes the current day and zone to resolve weekdays and `today`.
  - Create, create Subtask and the edit-sheet commit write the Due date in the same one write as Title, Priority and Tags.
- **Notification plan in the core** (the one new seam): a pure function from the Open Tasks, "now" and the Device's zone to the list of notifications to schedule: a stable id per Task, the moment (9:00 local for a date alone, the Due time otherwise), the Title and the Task's id. Moments not after "now" are left out. The clients only register this list, replacing what they registered before, and send nothing else. This keeps all rules in Rust, testable without a Device.
- **Apple notifications** (ADR-0042): `UNUserNotificationCenter` local notifications, scheduled from the plan after launch, after every Sync and local change, and on a zone or significant-time change. iOS allows 64 pending notifications, so only the soonest 64 (macOS likewise) are registered, and the plan is rebuilt as time passes. The permission prompt appears the first time a Due date is set. A category with a **Done** action Closes the Task as Done through the core, even from the background, and Syncs as any Close. Tapping opens the Task's sheet. If permission is denied, Settings shows a line pointing to system settings.
- **Apple UI**: a "Due" row in the Task sheet with the native `DatePicker`, a Time toggle and a clear button, and the same row in the phone properties sheet. The list row shows the Due date right-aligned in the Tags row, with Tags left-aligned; a Task with a Due date but no Tags still shows the row. The text is `Today`, `Tomorrow`, a weekday within the week, otherwise `3 Jun`, plus the time. Colours: red overdue, green today, violet later (system colours, for light and Dark mode), with VoiceOver reading the meaning. Native UI only.
- **Web**: the hand-written wasm bindings (ADR-0014) carry the Due date, Query, Sort and Quick Add. The sheet uses native `<input type="date">` and `<input type="time">`; the row matches the Apple one. No notifications.
- **Bindings**: UniFFI (`penta-bindings`) and wasm gain the Due date on a Task, the Sort key, Quick Add's day and time, and the notification plan (Apple only needs it).

## Testing Decisions

- **Test external behaviour at the highest seams**, in `penta-tasks`, with fixed "now" and zones (including a zone change and a day boundary). Rust tests live in the source files.
- **Store**: set, change and clear a Due date and time; file contents; the single History entry; an unknown front-matter key preserved on write; two Devices' edits merged with the later winning as one value. Prior art: the existing Priority and merge tests on a temporary folder.
- **Query**: every operator against `today`, `tomorrow` and ISO dates; `!due`; combined with Tags; `@due` as a Tag; bad dates refused; the day boundary across zones. Prior art: `query.rs` tests.
- **Sort**: Due date ascending and descending, undated last, ties in Manual order, Subtasks of one Parent in Subtask order. Prior art: the Priority Sort tests.
- **Quick Add**: each word and non-word (`Today`, `tomato`, `2025-13-45`, a lone `14:00`), `tod`/`tom`, weekday on its own weekday, order of day and time, the last winning, Ignore, start from a saved Title, UTF-16 positions after an emoji. Prior art: the Quick Add tests.
- **Notification plan**: date alone at 9:00 local, Due time at its moment, past moments left out, a zone change re-timing a date alone but not a Due time, Closed or undated Tasks absent, Subtasks and Blocked Tasks included, the 64 soonest, stable ids. This is the only logic behind notifications, so the Apple side needs no logic tests.
- **Apple and web**: thin model tests (`TasksModelTests`, `TasksModel.test.ts`) that the sheets pass the Due date, and Quick Add's results, to the store. One UI test for the picker row and one for the row's date. Check colours and alignment by eye with `make screenshot` in light and Dark mode. Notifications are checked by hand on a Device, since XCUITest can't see them.

## Out of Scope

- Recurrence, snoozing, and any other notification action than Done
- A time of day per notification other than the fixed 9:00, and a Setting for it
- Push notifications and a server (ADR-0042); notifications on the web
- Rejecting a Task from a notification
- Due dates that pass down from a Parent, or that block anything
- `3.6.` dates, `2pm` times, `tues` and other abbreviations, and non-English words
- Grouping by date, and relative Query terms beyond `today` and `tomorrow`
- Automatic rescheduling of overdue Tasks

## Further Notes

- Build order: the Due date in the store, then Query, Sort and Quick Add, then the notification plan, then the Apple UI and notifications, then the web.
- Report the `.wasm` growth (raw and `gzip -9`) when web support lands, as in ADR-0016.
- Terms are in the Tasks glossary; the notification decision is in ADR-0042.
