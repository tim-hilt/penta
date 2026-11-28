# Group by: a Filter's Tasks in one Group per Tag

Status: ready-for-agent
**ADRs:** ADR-0023, ADR-0024, ADR-0025, ADR-0027

## Problem Statement

The user keeps "projects" as Tags (`@work`, `@private`) and doesn't want Projects as a concept of their own. A Filter can be Sorted, but it can't be split by those Tags. A Filter that mixes work and private Tasks therefore shows one flat list. To see what belongs where, the user has to build one Filter per Tag.

## Solution

A Filter can **Group by** an ordered list of existing Tags.

- **Layout:** the Tasks carrying none of the Tags come first, without a heading. After them comes one **Group** per Tag, in the listed order, each under a heading with the Tag's name in its Tag Color. A heading shows even when its Group is empty.
- **Membership:** each Task is placed by its own Tags, Subtasks included. A Task carrying several of the Tags shows in each of their Groups.
- **Order:** each Group keeps its own Manual order. The Filter's Sort applies within each Group.
- **No cross-Group drags:** a Task changes Groups when its Tags change.
- **Setting it:** Group by is typed in the Filter editor, below the Query, as `@work @private`. Typing `@` suggests existing Tags.
- **Delete a Tag:** the Tag is also taken out of every Group by.

## User Stories

### Setting Group by

1. As a user, I want to give a Filter a Group by of Tags, so that its Tasks are split by my project Tags.
2. As a user, I want to type Group by as `@work @private` below the Query in the Filter editor, so that setting it works like writing a Query.
3. As a user, I want the order I type the Tags in to be the order of the Groups, so that I decide which project comes first.
4. As a user, I want Tag suggestions while I type `@…` in the Group-by field, leaving out Tags already in it, so that I pick from my existing Tags.
5. As a user, I want Save refused, with the reason shown inline, when the Group-by field names an unknown Tag, so that every Group belongs to a real Tag.
6. As a user, I want Save refused, with the reason shown inline, when the Group-by field contains a Wildcard or text that isn't a Tag, so that Group by stays a plain list of Tags.
7. As a user, I want a Tag I list twice to be kept once without a warning, so that a slip doesn't block me.
8. As a user, I want to give a new Filter a Group by when I create it, so that I don't need a second step.
9. As a user, I want to clear the Group-by field, so that the Filter shows one list again.
10. As a user, I want a Filter's Group by to be the same on every Device, so that my lists look the same everywhere.
11. As a user, I want the Filters list to show a Filter's Title and Query as before, without its Group by, so that the list stays lean.

### Seeing Groups

12. As a user, I want the Tasks carrying none of the Group-by Tags at the top, without a heading, so that Tasks I haven't sorted into a project stand out.
13. As a user, I want each Group under a heading with its Tag's name in its Tag Color, so that I recognise the project at a glance.
14. As a user, I want a Group's heading shown even when the Group has no Tasks, so that I can see what the Filter groups by without opening the editor.
15. As a user, I want a Task carrying two Group-by Tags to show in both Groups, so that a Task serving two projects shows up in both.
16. As a user, I want a Subtask grouped by its own Tags, so that Groups follow the same rule as the Query.
17. As a user, I want sibling Subtasks within one Group to keep their Subtask order, so that grouping never shuffles them.
18. As a user, I want a Grouped Filter that is Sorted by Priority to Sort the Tasks within each Group, so that grouping and sorting combine.
19. As a user, I want a Group-by Tag that the Query excludes to show only an empty heading, without a warning, so that the Filter stays as I wrote it.
20. As a user, I want Grouped Filters to work the same on the Mac, iPad, iPhone and the web, so that I don't relearn anything per Device.

### Ordering within Groups

21. As a user, I want to drag a Task within its Group, so that I order each project on its own.
22. As a user, I want dragging a Task in one Group to leave its place in its other Groups untouched, so that a drag only changes what I see.
23. As a user, I want to drag a Task among the Tasks without a Group, so that I can order those too.
24. As a user, I want dropping a Task among Tasks of its own Priority in a Sorted Filter to keep the Sort, so that small adjustments don't undo it.
25. As a user, I want dropping a Task elsewhere in its Group to turn the whole Filter Manual, keeping the order shown in every Group, so that the Sort behaves as it does today.
26. As a user, I want a drag across Groups to be impossible, so that no gesture changes my Tags silently.
27. As a user, I want a new Group, or a Filter newly Grouped, to start in the order the Filter showed before, so that my existing Manual order carries over.
28. As a user, I want a Tag taken out of Group by to lose its Group's order, so that adding it back later starts again from the Filter's order.
29. As a user, I want a Task's place in a Group dropped once it no longer carries that Tag, so that it starts without a place if it comes back.
30. As a user, I want two Devices that each reorder a different Group to keep both orders after Sync, so that concurrent drags don't overwrite each other.

### Tasks changing and Closing

31. As a user, I want a Task to move into a Group as soon as I give it that Tag, so that the Filter stays current.
32. As a user, I want a Task Closed from one Group to disappear from every Group it was in, so that a Task is Closed once.
33. As a user, I want Revert to bring a Task back to each of its Groups at its old place, so that Revert takes back the Close completely.
34. As a user, I want Quick Add in a Grouped Filter to start the new Task with the Tags its Query requires and no Group's Tag, so that new Tasks land among the Tasks without a Group.

### Tags

35. As a user, I want Delete a Tag to take that Tag out of every Filter's Group by, so that no heading of a Deleted Tag stays behind.
36. As a user, I want a Tag Deleted on one Device while another adds it to a Group by to come back grey after Sync, so that neither change is lost silently.
37. As a user, I want a Group's heading to follow the Tag's Tag Color when it changes, so that headings match the Tag everywhere.

## Implementation Decisions

### Core (`tasks` crate, the Tasks store)

- `Filter` gains `group_by`: its Tags, in order, without `@`.
- Creating and editing a Filter take the Group-by text as typed, as they take the Query. The core parses it into Tags: it trims each `@`, splits on whitespace and drops repeats. It refuses an unknown Tag, a Wildcard or an invalid Tag with new `Error` variants before saving anything. Empty text means no Group by.
- A check of the Group-by text without saving, like `check_query`, gives the editor its inline reason.
- `filter_rows` is replaced by one call returning the Filter's **Groups**, each as `{ tag: Option<String>, rows: Vec<Row> }`:
  - First comes the Group with no Tag, always present even if it is empty. Then one entry per Group-by Tag, in order, even if it is empty.
  - A Filter without Group by returns only the no-Tag entry.
  - Within a Group, Tasks are ordered as `shown_in` orders them today: by the Group's places, then by `created`, then by Sort, with Subtask order refilled.
- `move_in_filter` gains the Group (`None` for the no-Tag Group). `task` and `before` must both be shown in that Group, or the call fails with `NotFound`. The Sort rules of today apply within the Group, and turning Manual gives every Task in every Group its shown place, in one write.
- The Manual-from-Priority case of `set_sort` gives places to every Group.
- When `group-by` is set or a Tag is added to it, the same write seeds the new Groups' places from the order the Filter showed before the edit.
- `rewrite_filter` drops places of Tasks no longer shown in their Group, and places of Groups no longer in `group-by`.
- Delete a Tag takes the Tag out of every Filter's `group-by`, with its places. The same safe-to-repeat step that removes it from every Task does this.
- Reading Filters adds a Group-by Tag that is missing from the Tags file back, grey. This is the same `remember_tags` path the Task files use (ADR-0023).
- `required_tags` is unchanged.

### File format and Sync (ADR-0027)

- New scalar `group-by`: Tags separated by spaces, without `@`. It is absent when there is no Group by.
- `places` entries: `<task-id> <position>` for the no-Tag Group, `<tag> <task-id> <position>` for a Group. The two forms are told apart by their field count.
- The Filter merge keys `places` by everything before the last field (Group and Task ID), not by the first field. `group-by` merges as one scalar, the newer `updated` winning, like `sort`.

### Clients

- **Bindings** (UniFFI and wasm-bindgen): expose `group_by` on `Filter`, the Groups call, the Group-by check, `group_by` on create and edit, and the Group on `move_in_filter`.
- **Apple:**
  - The Filter's list shows the no-Tag Group's rows first, without a header, then one native `Section` per Group, headed by the Tag name in its Tag Color.
  - Drags stay within their Section.
  - The Filter editor gets a Group-by text field below the Query, with Tag suggestions and inline errors as the Query has.
- **Web:** the same, in `TasksView`, `RowDrag` and `FilterDialogs`.

## Testing Decisions

- Test external behavior through the highest seam: the `Tasks` store's public calls, plus the file it writes where the format is the contract. Don't test private helpers.
- **Store** (in-source Rust tests in the Filters module), with the existing Filter tests as prior art (`a_filter_shows_the_open_tasks_its_query_matches_…`, `deleting_a_tag_leaves_every_filters_query_as_it_is`, the `move_in_filter` and `set_sort` tests):
  - Groups come in order, with the no-Tag Group first and empty Groups present.
  - A Task with two Tags is in two Groups; Subtasks go by their own Tags.
  - Group order is per Group and seeded on edit.
  - Places are dropped when a Tag leaves Group by or a Task leaves a Group.
  - A Sorted Filter turns Manual on a drop across Priorities in a Group.
  - Unknown Tags, Wildcards and invalid text are refused; repeats are dropped.
  - Delete a Tag takes the Tag out of Group by.
  - Close and Revert work across Groups.
- **Merge** (Filters sync module, existing merge tests as prior art): Group places merge per Group and Task, and `group-by` merges as a scalar.
- **Cross-Device** (cloud sync tests, `a_tag_put_on_a_task_while_another_device_deleted_it_comes_back_grey…` as prior art): a Tag Deleted on one Device while another adds it to a Group by comes back grey.
- **Clients:** thin model tests only, in `TasksModelTests.swift` and `TasksModel.test.ts`, for Groups reaching the view and a drag passing its Group. One UI test in `TasksUITests` for headings, including an empty one.

## Out of Scope

- Wildcards in Group by.
- Dragging across Groups, or anything else that changes Tags through a Group.
- Collapsing Groups, and counts on headings.
- A Quick Add per Group.
- Showing Group by in the Filters list.
- Projects as a concept.

## Further Notes

- A Device on an older version reads `<tag> <task-id> <position>` entries as places of unknown Tasks and drops them when it rewrites the Filter. Update every Device before using Group by.
- Unlike a Query, Group by never names an unknown Tag. ADR-0027 records why Delete a Tag rewrites Filters here but not for Queries.
