# Lists and Sort: every list is a Filter, Sorted by Priority or in Manual order

Status: ready-for-agent
**ADRs:** ADR-0019, ADR-0020, ADR-0021, ADR-0023, ADR-0024, ADR-0025, ADR-0026

## Problem Statement

The user plans in two fixed lists, Active and the Backlog. A Task belongs to one of them through its file's planning state, so Filters can only look at Active. Each list is only in Manual order. The user can't see a list by Priority without dragging every Task by hand, and a Task added to that list doesn't land among its peers. Closed Tasks stay on disk for good, and their files and a History nobody reads pile up.

## Solution

- **Every list is a Filter.** Active and the Backlog are no longer lists of their own. Backlog becomes the Tag `backlog`. A bare `*` Query matches every Open Task. The migration creates three Favorites:
  - **All Tasks** (`*`)
  - **Active** (`!@backlog`)
  - **Backlog** (`@backlog`)

  Each is an ordinary Filter that can be edited and Deleted.
- **Sort.** Each Filter is Sorted by Priority, Ascending or Descending, or is in Manual order.
  - The choice is kept in the Filter and Synced.
  - While Sorted, every Task, new or changed, shows in its sorted place. Tasks with the same Priority keep their Manual order.
  - Dragging inside a Priority group keeps the Sort. Dragging across groups turns the order shown into the Manual order.
  - In Manual order, Tasks that join go to the end.
- **Subtask order.** Each Parent's Subtasks have one order, the same in the Task's sheet and in every Filter, dragged in either.
- **Closing Deletes.** Done and Rejected both Delete the Task's file, with its Open Subtasks, once the Revert toast is gone. The History is removed.

## User Stories

### Filters replace Active and Backlog

1. As a user, I want every list of Tasks to be a Filter, so that one concept covers all my lists.
2. As a user, I want a `*` Query that matches every Open Task, with or without Tags, so that I can have an All Tasks list.
3. As a user, I want All Tasks to be a Filter I can Delete, so that I'm never stuck with a list I don't use. Bringing it back is one Filter with `*`.
4. As a user, I want Backlog to be the Tag `backlog`, so that planning later is just tagging.
5. As a user, I want to move a Task to or from the Backlog by adding or Removing `@backlog`, including through Quick Add, so that I need no special action.
6. As a user, I want a Filter to show every Open Task its Query matches, so that a Filter isn't limited to some hidden list.
7. As a user, I want Blocked Tasks and Subtasks shown when they match, each matched on its own Tags, as in Filters today, so that a Filter shows exactly what its Query says.
8. As a user, I want a Task I create inside a Filter to get the Tags its Query requires, so that it stays in the Filter I created it in.
9. As a user, I want "required Tags" to mean the plain `@tag` terms joined by `&`, without Wildcards, so that `@work & !@review` adds `work` and `@a | @b` adds nothing.
10. As a user, I want a new Subtask to start with its Parent's Tags, so that it shows in the same Filters as its Parent.
11. As a user, I want later changes to a Parent's Tags to leave its Subtasks' Tags alone, so that each Task keeps its own Tags.
12. As a user, I want the Tasks bar to show my Favorites, then the Filters list, so that the lists I chose come first.
13. As a user, I want each Device to open the list I last had open, so that the app opens where I left it.
14. As a user, I want the first Favorite to open when that list is gone, or the Filters list when there are no Favorites, so that launch never shows a missing list.
15. As a user, I want "Move to Backlog" and "Make Active" gone from the context menu, so that the menu offers only what still means something.
16. As a user, I want a Task's creation to no longer ask Active or Backlog, so that adding is one step.

### Sort

17. As a user, I want to Sort a Filter by Priority, so that the most urgent Tasks come first.
18. As a user, I want to reverse the Direction, so that I can see P4 first when I'm looking for small things.
19. As a user, I want P1 first as the default Direction, so that the first Sort shows what matters most.
20. As a user, I want each Filter to keep its own Sort, so that All Tasks can be Sorted while Backlog stays in Manual order.
21. As a user, I want a Filter's Sort the same on every Device, so that I set it once.
22. As a user, I want the later choice to win when two Devices change one Filter's Sort before Syncing, so that the result is predictable.
23. As a user, I want Subtasks Sorted by their own Priority among the other rows, so that a P1 Subtask isn't buried under its P4 Parent.
24. As a user, I want Tasks with the same Priority to keep their Manual order, so that sorting doesn't scramble my plan within a Priority.
25. As a user, I want reversing to flip only the Priority groups, not the order within each group, so that my order among equals stays.
26. As a user, I want a new Task in a Sorted Filter to land at the end of its Priority group, so that new Tasks adhere to the Sort.
27. As a user, I want a Task that newly matches a Sorted Filter, for example by gaining a Tag, to take its sorted place, so that the Sort holds for every Task.
28. As a user, I want a Task whose Priority I change to move to its new place right away while the Filter is Sorted, so that the Sort stays true.
29. As a user, I want dragging a Task within its Priority group to keep the Filter Sorted, so that I can fine-tune among equals.
30. As a user, I want dragging a Task to another Priority group to switch the Filter to Manual order, with the order shown kept and the Task where I dropped it, so that the list doesn't jump.
31. As a user, I want new Tasks to go to the end of a Filter in Manual order, so that my order isn't disturbed.
32. As a user, I want picking Manual from the Sort menu to keep the order shown as the Manual order, so that nothing jumps.
33. As a user, I want picking Priority again to re-sort the Filter and discard its Manual order, so that I can start over.
34. As a user, I want a Task's sheet to list its Subtasks in their Subtask order, and to drag them there, so that I plan the order I'll work on them in.
35. As a user, I want a Sort menu in the Filter's toolbar, with the Sort keys (Priority, Manual) checked as chosen and a Direction section (Ascending, Descending), so that sorting is where I expect it.
36. As a user, I want the Direction section hidden while Manual is checked, so that the menu only offers what applies.
37. As a user, I want a Sort to leave the Task files alone, so that sorting causes no Sync conflicts on the Tasks.

### Subtask order

38. As a user, I want one Subtask order per Parent, the same on every Device, in the sheet and in every Filter, so that the order I work in is never contradicted.
39. As a user, I want a new Subtask at the end of its Subtask order, so that my plan isn't disturbed.
40. As a user, I want siblings shown in one Filter to keep their Subtask order among themselves, while the Filter decides which rows they take, so that the Filter's own order and the Subtask order both hold.
41. As a user, I want a Sorted Filter to keep siblings in their Subtask order too, even if that puts a P3 Subtask above its P1 sibling, so that the order I chose wins over the Sort.
42. As a user, I want dragging a Subtask past a sibling in a Filter to change its Subtask order everywhere, so that I can plan from any list.
43. As a user, I want dragging a Subtask without passing a sibling to change only that Filter's order, so that other lists stay as they are.

### Closing Deletes

44. As a user, I want a Done Task's file Deleted, so that Task files don't pile up.
45. As a user, I want a Rejected Task's file Deleted too, so that a Task created by mistake leaves no trace.
46. As a user, I want Done and Rejected to stay separate actions, so that I say what I mean and each can change later on its own.
47. As a user, I want Closing a Task to Delete its Open Subtasks with it, so that no orphans are left.
48. As a user, I want Revert to still bring a Closed Task back while its toast shows, so that a mis-tap costs nothing.
49. As a user, I want a Close to win over an edit made on another Device before they Synced, so that a Closed Task doesn't come back.
50. As a user, I want a row to show how many Open Subtasks are left instead of "done/total", so that the count means something without Closed Subtasks.
51. As a user, I want a Task Blocked by a now-Closed Task to be no longer Blocked, so that Closing a Blocker unblocks.
52. As a user, I want a Link to a Closed Task to behave like a Link to any Deleted Item, so that it never opens a ghost.
53. As a user, I want no History kept, so that nothing I don't use is stored or Synced.

### Migration

54. As a user, I want every Backlog Task, Subtasks included, to get the Tag `backlog`, so that nothing changes list.
55. As a user, I want three Favorites created (All Tasks `*`, Active `!@backlog`, Backlog `@backlog`, in that order), so that I start where I left off.
56. As a user, I want Active and Backlog to keep their old order, and All Tasks to show Active's order followed by Backlog's, so that nothing is reshuffled.
57. As a user, I want my existing Filters to keep showing what they showed, in the order they showed it, so that the migration changes no Filter's content.
58. As a user, I want two Devices migrating before they Sync to end with one set of the three Filters, not two, so that the Filters list doesn't duplicate.
59. As a user, I want the migration to run once per Device, so that Filters I Delete later don't come back.
60. As a user, I want existing Done and Rejected Task files Deleted, so that the clean-up starts right away.
61. As a user, I want the History folder Deleted on every Device, so that nothing of it is left behind.
62. As a user without Cloud Backing, I want everything above to work on my one Device, so that Sync stays optional.

## Implementation Decisions

- **Seams**: the Tasks store's public API in `crates/tasks` and the Tasks and Filters merge hooks. Bindings, the Apple model and the web model stay thin over them.
- **Task file**:
  - Keys: `id`, `title`, `priority`, `parent`, `subtask-position`, `tags`, `blocked-by`, `created`, `updated`.
  - `subtask-position` is a Subtask's fractional key among its siblings (its Subtask order); equal keys tie-break by Item ID. A sheet drag rewrites one file, or the ones sharing a key, as `place` does today. A new Subtask goes at the end.
  - `state`, `position` and the older `order` are dropped.
  - `created` is set once, at creation, in UTC ISO 8601. It orders Tasks that have no place in a Filter, and is no Sort key.
  - A file with `state`, `position` or `order` is legacy and is migrated on read.
- **Filter file** (ADR-0024, ADR-0025):
  - New scalar `sort`: absent or `manual` for Manual order, `priority ascending` (P1 first) or `priority descending`.
  - One scalar keeps the Sort key and Direction together, so they merge as a pair: the newer `updated` wins.
  - A value this version doesn't know is kept as written and read as Manual, so later Sort keys don't break older Devices.
- **Query**:
  - A bare `*` atom matches every Task.
  - New `required_tags()`: the positive `@tag` atoms without Wildcards when the Query is one `&` chain, else none.
- **Order of a Filter**:
  - Manual order: placed Tasks by `places`, then unplaced ones by `created`, then by Item ID.
  - Sorted: by Priority in the Direction; within a Priority, the Manual order.
  - Then, in either case, the Subtask order: the rows taken by the Subtasks of one Parent are refilled with those Subtasks in their Subtask order. Other rows don't move.
  - Creating a Task writes no Filter file.
- **Store API changes**:
  - `Planning` and everything taking it go: listing Active or Backlog, `plan`, the planning argument of create, and `SubtaskNotPlannable`.
  - `create` takes an optional Filter ID whose required Tags it adds.
  - `create_subtask` copies the Parent's Tags.
  - New `set_sort(filter, sort)`. `Sort` is an enum `Manual | Priority(Direction)`, shaped so that a new key is one more variant.
  - `move_in_filter` keeps a Priority Sort when the drop stays within the moved Task's Priority group. Otherwise it writes places for every Task shown, in the order shown with the drop applied, and sets Manual, in one write.
  - `set_sort(Manual)` writes places for the order shown.
  - `set_sort(Priority(_))` clears `places`.
  - `move_in_filter` of a Subtask that passes a sibling shown in the Filter also moves it in its Subtask order, to just after the last sibling it now follows (or before the first, at the start).
  - `subtasks(parent)` lists Open Subtasks in Subtask order; `move_subtask` writes `subtask-position`.
  - Rows carry `open_subtasks` in place of `subtasks_done` and `subtasks_total`.
- **Closing**:
  - On commit (after the Revert toast), the store Deletes the files of the Task and its Open Subtasks.
  - The merge hook already lets a Delete win over a concurrent edit (ADR-0020), and Blocked by pointing at a missing Task is already dropped (ADR-0021).
- **Removed**:
  - The History module and its Sync folder.
  - The Device ID, which only named History files.
  - The Device cache of Task files, which only kept Closed Tasks out of memory (ADR-0026).
- **Migration** (in the store's open, once per Device, recorded in the Device folder):
  - Legacy Task files:
    - A `backlog` state adds the Tag `backlog`.
    - `done` and `rejected` files are Deleted.
    - `state`, `position` and `order` are dropped. A Subtask's `subtask-position` is numbered from its siblings' old order.
    - `created` comes from the Task's History `created` line, else its file's modification time.
    - `updated` is kept, so that a Device that hasn't migrated yet doesn't win merges just by being older.
  - The three Filters get fixed IDs, so two Devices' migrations merge. Their places are numbered from the old lists' orders, the old `order` derivation included.
  - Each existing Filter's Query becomes `(<query>) & !@backlog`, and its order shown is written as its places.
  - Then `Tasks/.history/` is Deleted.
- **Sort menu**:
  - Apple: a native `Menu` in the Filter's toolbar with a `Picker` of the Sort keys and a `Picker` for the Direction.
  - Web: the same, as a native menu or popover in the Tasks view.
  - The key list is built from the core's `Sort` variants, so a new key adds a row.
- **Last list**: still remembered per Device. A missing list falls back to the first Favorite, then the Filters list.
- **Bindings** (UniFFI, wasm-bindgen): mirror the store API changes, and drop the History folder from both lists of Sync folders.

## Testing Decisions

- Good tests drive public interfaces and check observable results: which Tasks a Filter shows and in what order, file contents after a migration or merge, and which files exist after a Close. They never check internals.
- **Query** (prior art: tests in `query.rs`): `*`, `required_tags` for chains, `|`, `!` and Wildcards.
- **Tasks store** (prior art: tests in `store.rs` and `store/filters.rs`, over `MemoryFiles`):
  - The order of unplaced Tasks by `created`.
  - Sort by Priority in both Directions, ties in Manual order, and Subtasks sorted by their own Priority.
  - New, newly matching and re-prioritised Tasks in their sorted place.
  - A drag within a group keeps the Sort; a drag across groups and picking Manual freeze the order shown; picking Priority again clears places.
  - Creating in a Filter adds its required Tags; a new Subtask copies its Parent's Tags.
  - A Close Deletes the files of the Task and its Open Subtasks only after commit; Revert leaves the files.
  - Subtask order: sheet drags, new Subtasks at the end, siblings refilling their rows in Manual order and when Sorted, a Filter drag passing a sibling changing it, one passing none not.
- **Migration** (prior art: the `order` to `position` derivation tests in `store.rs`):
  - legacy files rewritten as above
  - Closed files and History gone
  - the three Filters, with their places
  - existing Filters showing the same Tasks in the same order
  - one run per Device
  - two Devices' results merging into one set of Filters
- **Merge hook** (prior art: `sync.rs` tests): the `sort` scalar merging by newer `updated`, and Delete against an edit.
- **Apple** (prior art: `TasksModelTests.swift`):
  - the bar entries
  - the last list and its fallback
  - the Sort menu state
  - Check the layout by eye with `make screenshot SCREEN=tasks`.
- **Web** (prior art: `TasksModel.test.ts`, `CloudBackingTasks.test.ts`): the same model behaviour, and Sync without the History folder.

## Out of Scope

- Sort keys other than Priority, among them Created.
- Showing Closed Tasks anywhere, or any record of them.
- A Delete action for Tasks besides Done and Rejected.
- Mixed app versions on one user's Devices after the migration.
- Pre-filling Quick Add with a Filter's required Tags as visible Shortcuts (they are added on save).

## Further Notes

- Domain terms (Filter, Manual order, Subtask order, Sort, Sort key, Direction, Sorted, Close) are in the Tasks glossary. Active, Backlog and History are gone from it.
- `.scratch/tasks/issues/15-web-closed-tasks-cost.md` becomes moot once Closed files are Deleted.
- Settled after the grilling, while writing the spec:
  1. **`created` in the Task file.** Without a place, Tasks need *some* lasting order so that new ones land at the end. A creation time is the smallest such key. It is not a Sort key.
  2. **Existing Filters keep their meaning.** The migration adds `& !@backlog` to their Query and freezes their order. Otherwise they would suddenly show Backlog Tasks.
  3. **The last list stays remembered per Device.** The grilling settled "launch opens the first Favorite" on the false premise that this would be a new setting. It already exists, so it is kept, with the first Favorite as the fallback.
  4. **The Device cache is removed.** With Closed Tasks Deleted, every file is Open and few, so the cache saves nothing.
- Commits use `feature!: `, since the file format and lists change.
