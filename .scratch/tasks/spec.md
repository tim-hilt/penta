# Tasks: first iteration

Status: ready-for-agent
**ADRs:** ADR-0011, ADR-0016, ADR-0017, ADR-0019, ADR-0020, ADR-0021, ADR-0022

## Problem Statement

Tasks is the first Context in the app, yet it only says "Coming soon". The user keeps their things to do in Todoist, apart from their Notes, Drawings and Books, and in a format they can't read or keep themselves. They want to separate what they plan to do now from what can wait, break big Tasks into Subtasks, see what is Blocked by what, and keep a record of when Tasks were created and Closed, so they can analyse their work later.

## Solution

The Tasks Context lists the Active Tasks and the Backlog, and looks and works like Todoist's list. Each row has a circle on the left, coloured by Priority; tapping it marks the Task Done. Next to the circle are the Title, the Description (faded and truncated) and the Tags (more faded still). Each Task has a required Title, a plain-text Description, a Priority (P1–P4) and lowercase Tags. Tasks nest as Subtasks under at most one Parent, and keep a manual order among their siblings. A Task can be Blocked by other Tasks.

A Task is Closed as Done with its circle, or as Rejected from its context menu (right click or long press). Rejecting is also how a Task created by mistake goes away: Tasks are never Deleted. After either one, a toast offers to Revert it for a few seconds.

Each Task is a plain Markdown file in the `Tasks` folder, readable outside the app, and Synced by Cloud Backing like every other Context. A per-Device History records, by Item ID only, when Tasks were created, made Active, moved to the Backlog, Done and Rejected.

## User Stories

### Lists

1. As a user, I want the Tasks Context to show my Active Tasks, so that I see what I plan to do now.
2. As a user, I want to switch to the Backlog, so that I can see what I've put off for later.
3. As a user, I want each Task's Title shown at the top of its row in the primary text colour, so that I can scan the list quickly.
4. As a user, I want the Description shown below the Title in a faded colour, on one line and truncated with "…" if too long, so that the list gives context without clutter.
5. As a user, I want a Task's Tags shown below the Description in an even fainter colour, by name with no icon, so that I see what it belongs to without noise.
6. As a user, I want a row without a Description or Tags to be just as tall as its content, so that short Tasks stay compact.
7. As a user, I want a circle on the left of each row, so that I can see where to tap to finish a Task.
8. As a user, I want the circle coloured by Priority (P1 red, P2 orange, P3 blue, P4 grey), so that urgent Tasks stand out at a glance.
9. As a user, I want Subtasks shown indented under their Parent, so that I see how a Task breaks down. _(Superseded by .scratch/navigation-overhaul/spec.md.)_
10. As a user, I want to collapse and expand a Parent's Subtasks, so that big Tasks don't flood the list. _(Superseded by .scratch/navigation-overhaul/spec.md.)_
11. As a user, I want a Blocked Task marked, so that I don't start what I can't finish yet.
12. As a user, I want Closed Subtasks shown struck through under their Open Parent, so that I see the progress of a Task. _(Superseded by .scratch/navigation-overhaul/spec.md.)_
13. As a user, I want Closed top-level Tasks gone from the lists, so that the lists show only what's left to do.
14. As a user, I want an empty Active list or Backlog to say so plainly, so that I know nothing is missing.
15. As a user, I want rows separated by thin dividers like in Todoist, so that the list reads calmly in light and Dark mode.

### Creating

16. As a user, I want to add a Task by typing its Title, so that capturing is fast.
17. As a user, I want to choose Active or Backlog when creating a Task, with Active as the default, so that a new Task lands where I plan it.
18. As a user, I want a Task without a Title to be impossible to create, so that every Task says what it is.
19. As a user, I want the Title kept to one line and trimmed, so that lists stay tidy.
20. As a user, I want to add a Subtask under a Task, so that I can break it down. *(Its "under a Task" form, from the row's context menu, is superseded by `.scratch/subtasks-in-sheet/spec.md`.)*
21. As a user, I want a new Subtask to follow its top-level Task's Active or Backlog, so that I never have to set it twice.
22. As a user, I want a new Task to start at P4, so that only what I mark as urgent stands out.

### Editing

23. As a user, I want tapping a row (outside its circle) to open the Task for editing, so that details are one tap away.
24. As a user, I want to edit a Task's Title, so that I can correct or sharpen it.
25. As a user, I want to write a plain-text Description, so that I can keep details with the Task.
26. As a user, I want to set a Task's Priority from P1 to P4, so that I can say how urgent it is.
27. As a user, I want to add Tags to a Task, so that I can group related Tasks.
28. As a user, I want to remove Tags from a Task, so that Tags stay accurate.
29. As a user, I want the Tag field to show a list of existing Tags matching what I type, to pick from, so that I reuse Tags instead of making near-duplicates.
30. As a user, I want a Tag that doesn't exist yet to be created just by using it, so that tagging never stops me.
31. As a user, I want the Tag field to refuse uppercase letters, spaces and other characters outside `a-z`, `0-9`, `-` and `/`, with a short hint, so that Tags stay consistent.
32. As a user, I want an empty Tag, or one starting or ending with `/` or containing `//`, refused, so that `/` stays free for nested Tags later.
33. As a user, I want a Tag no Task uses any more to disappear from the suggestions, so that old Tags don't linger.

### Planning

34. As a user, I want to make a top-level Task in the Backlog Active from its context menu, so that I can pull it into what I'm doing now.
35. As a user, I want to move an Active top-level Task to the Backlog from its context menu, so that I can put it off.
36. As a user, I want a top-level Task's Subtasks to move with it between Active and the Backlog, so that a Task is never half planned.
37. As a user, I want to be unable to make a Subtask Active by itself, so that a Backlog Task never has Active parts.
38. As a user, I want to drag Tasks into my own order among their siblings, so that the list reflects what I'll do first.
39. As a user, I want my order to stay the same on all my Devices, so that I don't have to re-order on each one.
40. As a user, I want to move a Task under another Task, so that I can restructure as I learn more.
41. As a user, I want to make a Subtask top-level, so that a part can become a Task of its own. *(superseded by `.scratch/subtasks-in-sheet/spec.md`)*
42. As a user, I want a moved Task to follow its new top-level Task's Active or Backlog, so that the planning rule always holds.
43. As a user, I want moving a Task under its own Subtask refused, so that the structure stays a tree. _(The drag part is superseded by .scratch/navigation-overhaul/spec.md.)_

### Blocked by

44. As a user, I want to mark a Task as Blocked by another Task, so that I remember what has to happen first.
45. As a user, I want to remove a Blocked by, so that I can correct my plan.
46. As a user, I want a Task to stop being Blocked once every Task it's Blocked by is Closed, so that the marker means something.
47. As a user, I want to Close a Blocked Task anyway, so that the app doesn't stand in the way of reality.
48. As a user, I want a Task Blocked by itself, its own Parent or its own Subtasks refused, so that the plan stays sensible.
49. As a user, I want a Blocked by that would close a loop refused, so that no Tasks wait on each other forever.
50. As a user, I want to see which Tasks a Task is Blocked by, so that I know what to do first.

### Done, Rejected and Revert

51. As a user, I want tapping or clicking a Task's circle to mark it Done, so that finishing is one gesture.
52. As a user, I want the circle to fill with an inner dot, inset from its ring, when I mark a Task Done, so that I see at once that it worked.
53. As a user, I want a Done Task to stay in place with its filled circle until the toast goes away, then leave the list, so that I can still see what I just finished.
54. As a user, I want a context menu on each row, opened by right click or long press, so that less frequent actions are at hand without cluttering the row.
55. As a user, I want "Reject" in the context menu, so that I can drop a Task I've given up on, or created by mistake, without counting it as finished.
56. As a user, I want a Rejected Task to leave the list immediately, so that the app feels instant.
57. As a user, I want Closing a Parent to Close its Open Subtasks the same way, so that nothing is left dangling.
58. As a user, I want a toast saying which Task was Done or Rejected, with a Revert button, so that I can take back a slip.
59. As a user, I want Revert to bring the Task back exactly as it was, circle emptied and Subtasks included, so that the slip never happened.
60. As a user, I want tapping a filled circle again while its toast shows to Revert it, so that an accidental tap is undone where it happened.
61. As a user, I want a Reverted Close to leave no trace in History or on my other Devices, so that my analysis stays honest.
62. As a user, I want a new Close to make the previous one final at once, so that the toasts never pile up.
63. As a user, I want a pending Close made final when the app goes to the background, so that nothing is lost when I switch apps.

### History

64. As a user, I want the app to record when each Task was created, made Active, moved to the Backlog, Done and Rejected, so that I can analyse my work later.
65. As a user, I want History to hold only Item IDs and times, so that it says nothing about a Task's content.
66. As a user, I want Subtasks that move with their top-level Task to get History entries of their own, so that every Task's timeline is complete.
67. As a user with several Devices, I want every Device's History Synced, so that the analysis sees everything.

### Files and Sync

68. As a user, I want each Task kept as a Markdown file in a `Tasks` folder I can see in Files and Finder, so that my Tasks are mine and readable without the app.
69. As a user, I want a Task's file to keep its name when I change the Title, so that links and other tools don't break.
70. As a user, I want Title, Priority, Tags and planning readable as plain properties at the top of the file, and the Description as its text, so that the file reads like a Note in Obsidian.
71. As a user, I want properties other tools added to a Task's file kept when the app saves it, so that the app doesn't destroy their data.
72. As a user with Cloud Backing, I want my Tasks Synced to `penta/Tasks` like the other Contexts, so that all my Devices share them.
73. As a user editing different fields of one Task on two Devices, I want both edits kept, so that Sync never loses my work.
74. As a user adding different Tags to one Task on two Devices, I want both kept, so that Tags merge naturally.
75. As a user editing the same field on two Devices, I want the newer edit to win, so that conflicts resolve predictably.
76. As a user who removes a Task's file outside the app, I want that to reach my other Devices like any Delete, so that the folder stays the truth.
77. As a user, I want a Subtask whose Parent's file is gone to become top-level, so that it isn't lost.
78. As a user, I want Tasks that Sync left nested in each other to be untangled automatically, so that the list always shows a tree.
79. As a user, I want a Blocked by pointing at a missing Task to be ignored, so that nothing stays blocked forever.
80. As a user with years of Closed Tasks, I want the app to launch as fast as when I started, so that Closed Tasks cost nothing.

### Links and platforms

81. As a user, I want each Task to have a link (`/tasks/<id>`, `penta://tasks/<id>`), so that I can open it directly, like other Items.
82. As a user, I want Tasks in the Mac, iPad and iPhone apps with native controls, so that it feels like any other Apple app.
83. As a user, I want Tasks in the web app, looking and working the same, so that I can reach them where the native app isn't installed.

## Implementation Decisions

- **New crate `penta-tasks`** over `penta-base` (ADR-0017), with no other dependencies, and checked by the Makefile like `penta-drawing`. It holds all the Tasks rules. Clients only render and forward input.
- **One deep module, the Tasks store**, opened on a folder (like Books' Library). Its interface is the operations in the user's words:
  - list Active, list Backlog (Open Tasks as a tree, in manual order, with a Blocked flag)
  - get one Task
  - create (Title, Active or Backlog, optional Parent)
  - edit Title, Description, Priority and Tags
  - make Active, move to Backlog
  - move (new Parent or top level, position among siblings)
  - add or remove a Blocked by
  - close (Done or Rejected), pending until committed or reverted
  - commit pending
  - known Tags by prefix

  Refused operations return a typed error: empty Title, invalid Tag, Subtask made Active, moving into its own Subtree, Blocked by self, Parent, Subtask or a loop. There is no delete operation: Tasks are Rejected.
- **Task file** (ADR-0021): `Tasks/<id>.md`.
  - **Front matter keys:** `id`, `title`, `priority` (1–4), `state` (`active`, `backlog`, `done` or `rejected`), `parent`, `order`, `tags`, `blocked-by`, `updated` (UTC ISO 8601). The Description is the body.
  - **Subtask state:** an Open Subtask stores its top-level Task's `active` or `backlog`. Moving a top-level Task rewrites its Open Subtasks.
- **Front matter in `penta-base`**: a reader and writer for a YAML subset of scalars and block lists (`- item`) only, so Notes can reuse it. Unknown keys are kept on rewrite.
- **Tag validation in `penta-base`**, since Tags are app-wide. A Tag uses only `a-z`, `0-9`, `-` and `/`, is non-empty, has no leading or trailing `/` and no `//`, and has no length limit.
- **Manual order:** a fractional order key among siblings, so a move rewrites only the moved Task. Equal keys tie-break by Item ID.
- **Repair on read, never refuse** (ADR-0021):
  - an orphaned Subtask becomes top-level
  - a Parent cycle is cut at the smallest Item ID
  - a Blocked by pointing at a missing Task is ignored, and dropped at the next save
  - an Open Subtask's Active/Backlog follows its top-level Task's
  - Blocked-by loops left by Sync are tolerated
- **Merge hook** (ADR-0020): a `Tasks` implementation of the Sync engine's `Merge`, for `.md` files in the `Tasks` folder. It merges three-way against the base:
  - a field changed on one side takes that side
  - `tags` and `blocked-by` merge as sets
  - a field changed on both sides takes the newer `updated`
  - with no base, a field that differs takes the newer `updated`

  It doesn't transfer unparseable files and keeps only one version. Cloud Backing Syncs the `Tasks` folder alongside the others.
- **History** (ADR-0022): lines of `<time> <event> <id>`, with events `created`, `made-active`, `moved-to-backlog`, `done` and `rejected`.
  - Each Device appends to `Tasks/.history/<device>-<yyyy-mm>.log`, its own files only.
  - This needs a **Device ID**: a random ID generated once per Device by `penta-base`'s generator, kept on the Device and never Synced.
  - The history files Sync as a separate Context folder that is transferred, never merged (like Book Files in ADR-0020).
- **Revert**: a close is pending in the store, and nothing touches the files or the History until commit.
  - **Listing a pending close:** listing shows a pending Done Task in place, marked Done, and leaves a pending Rejected Task out.
  - **Revert** drops the pending change.
  - **Commit** happens on a new close, when the toast times out (about 5 s) or when the app goes to the background.
  - **Parents:** Closing a Parent is one pending change together with its Subtasks.
- **Device cache**: the store remembers each file's id, `state`, Parent and Title until the file's modification date changes. Launch reads only changed files and holds only Open Tasks in memory. The cache is never Synced.
- **Bindings**: a Tasks surface in `penta-bindings` (UniFFI) beside Books, and in the hand-written wasm bindings for the web (ADR-0014). The web stores the folder in the Origin Private File System.
- **Task row** (Apple and web alike, after Todoist):
  - **Left:** a circle ring coloured by Priority: P1 red, P2 orange, P3 blue, P4 grey (system colours, so they work in light and Dark mode). Tapping or clicking it marks the Task Done and fills it with an inner dot inset from the ring. Tapping it again while the toast shows Reverts.
  - **Right, stacked:** the Title in the primary text colour; the Description in the secondary colour, on one line and truncated; the Tags in the tertiary colour, as names separated by spaces, with no icon.
  - **Rows:** separated by thin dividers. Tapping the row outside the circle opens the Task for editing.
  - **Context menu**, opened by right click or long press: Reject, Make Active or Move to Backlog (top-level Tasks), and Add Subtask *(Add Subtask superseded by `.scratch/subtasks-in-sheet/spec.md`)*.
- **Apple UI**: replaces the Tasks "Coming soon" placeholder.
  - a native `List` with an Active/Backlog switch, and the Task rows above
  - a Task sheet for editing
  - native context menus, a toast with Revert, and drag to reorder and move
- **Web UI**: the same rows and flows, replacing the web shell's Tasks placeholder, with `/tasks` and `/tasks/<id>` routes (ADR-0018). The context menu opens on right click and on long press.
- **Links**: `penta://tasks/<id>` and `/tasks/<id>` open the Task. An unknown id lands on the Active list.

## Testing Decisions

- **Test behaviour through the Tasks store's interface only**, on a temporary folder: what listing shows after a sequence of operations (including pending Done and Rejected), which operations are refused, what the files and History contain after commit, and that Revert leaves both untouched. Don't test private helpers.
- **The merge hook** is tested on bytes: base, local and remote in, merged bytes out. Cover per-field, set and tie-break cases, plus no base.
- **Sync-made breakage** is tested by writing raw files into the folder (orphan, Parent cycle, missing Blocked by, mismatched Subtask state) and checking what listing shows.
- **The front-matter reader and writer and Tag validation** are tested in `penta-base`, including round-trips and that unknown keys are kept.
- **The cache** is tested by checking that an unchanged folder is listed without reading Task files, and that a file changed outside the app is picked up.
- **Rust tests live in the source files** (repo convention). Prior art: the `penta-books` store and sync tests (Library on a temp folder, `sync::merge` on bytes) and `penta-cloud`'s merge-hook tests.
- **Apple and web**: thin view-model tests in the style of `apple/pentaTests` and the web's vitest suites. Check the row layout against the Todoist look with `make screenshot`, in light and Dark mode.

## Out of Scope

- Deleting Tasks in the app (Reject takes its place)
- Reopening Done or Rejected Tasks, and any list of Closed Tasks
- Due dates, recurrence and reminders
- Renaming Tags, nested-Tag behaviour, and browsing by Tag
- Sorting, filtering and grouping
- Analysis or charts of the History
- Several Parents per Task
- Rich text in Descriptions
- Links from Tasks to other Items
- Swipe actions

## Further Notes

- Build order: `penta-base` additions (front matter, Tag, Device ID), then the `penta-tasks` store, merge hook and Sync wiring, then Apple, then web.
- Keep the wasm size in mind: report the `.wasm` growth (raw and `gzip -9`) when web support lands, as in ADR-0016.
