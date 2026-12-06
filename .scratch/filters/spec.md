# Filters: saved Queries over the Active Tasks

Status: ready-for-agent
**ADRs:** ADR-0019, ADR-0020, ADR-0021, ADR-0023, ADR-0024

## Problem Statement

The Active list holds every Task the user plans to do now, across work, home and everything else. To focus on one part, such as work Tasks that aren't waiting for review, the user has to scan the whole list by eye every time. Nothing saves a slice of the Tasks, gives it an order of its own, or offers it on every Device.

## Solution

A **Filter** is a Title plus a **Query** over Tags, such as `@work & !@in-review`. It shows the Active Tasks the Query matches and never looks at the Backlog.

- **Filters list**: a new last entry in the Tasks bar (after Active, Backlog and the Favorites) opens it. There the user creates, edits, reorders and Deletes Filters, and sees how many Tasks each one matches.
- **Favorites**: marking a Filter as a Favorite adds it to the bar, in the Filters list's order. The bar scrolls when it gets too wide.
- **Order**: inside a Filter, Tasks start in Active's order. The user can drag them into an order that belongs to that Filter alone.
- **Sync**: Filters are Synced across Devices.

## Prerequisites

- **Reorder bug**: dragging a Task in the Active list sometimes jumps back. The user saw it on iPhone with a P1 Task at the top. The core orders by `position` only, never by Priority. The suspected cause is Tasks that share the same `position`, which leaves no room between them; this is not confirmed. File it as its own ticket and fix it before Filter order is built, because a Filter's order uses the same placing logic.

## User Stories

### Filters list

1. As a user, I want a Filters entry at the end of the Tasks bar, so that I can reach all my Filters.
2. As a user, I want the Filters list to show every Filter with its Title, so that I find the one I want.
3. As a user, I want each Filter in the list to show how many Tasks it matches, so that I see at a glance where work is waiting.
4. As a user, I want to open a Filter from the list, so that I see its Tasks.
5. As a user, I want to order the Filters by hand by dragging, so that the ones I use most come first.
6. As a user, I want the Filters list to say so when there are no Filters, and offer to create one, so that an empty list isn't mistaken for a failure.

### Creating and editing

7. As a user, I want to create a Filter with a Title and a Query, so that I can save a slice of my Tasks.
8. As a user, I want the Title to be required, so that every Filter can be told apart in the list and the bar.
9. As a user, I want two Filters to be allowed the same Title, so that I'm never blocked by a name clash.
10. As a user, I want to change a Filter's Title and Query later, so that it can follow my needs.
11. As a user, I want a new Filter to appear at the end of the Filters list, so that the order I set isn't disturbed.
12. As a user, I want to Delete a Filter after a confirmation, so that I don't lose one by accident.
13. As a user, I want Deleting a Filter to leave every Task untouched, so that only the saved slice goes away.

### Query

14. As a user, I want `@tag` to match Tasks carrying that Tag, so that I can filter by Tag.
15. As a user, I want `!` to negate, so that I can leave out Tasks with a Tag.
16. As a user, I want `&` to require both sides, so that I can narrow a Filter.
17. As a user, I want `|` to accept either side, so that I can combine Tags.
18. As a user, I want parentheses to group parts of a Query, so that I can say exactly what I mean.
19. As a user, I want `!` to bind tightest, then `&`, then `|`, so that `@a | @b & !@c` means `@a | (@b & !@c)`, as in other filter languages.
20. As a user, I want spaces around operators to be optional, so that I can type a Query however I like.
21. As a user, I want `@work` to match only the Tag `work` and not `work/acme`, so that a Filter matches exactly what it names.
22. As a user, I want each Task matched on its own Tags only, so that a Subtask's place in a Filter doesn't depend on its Parent's Tags.
23. As a user, I want typing `@` in the Query to suggest my Tags as Quick Add does, so that I don't misspell them.
24. As a user, I want uppercase letters made lowercase and characters a Tag can't hold refused as I type, so that Tags in a Query look like Tags everywhere else.
25. As a user, I want a Query with a syntax error to show the error inline and not save, so that I fix it right away.
26. As a user, I want a Query naming a Tag that doesn't exist to be allowed and marked as unknown, so that I can prepare a Filter before using the Tag or before it Syncs.
27. As a user, I want a Query to keep naming a Tag after I Delete that Tag, so that `!@x` never silently starts meaning something else.

### Tasks in a Filter

28. As a user, I want a Filter to show only Active Tasks, so that the Backlog stays out of my focus.
29. As a user, I want Blocked Tasks shown when they match, so that a Filter shows exactly what its Query says.
30. As a user, I want Subtasks shown on their own when they match, showing their Parent's Title as in Active, so that I know where they belong.
31. As a user, I want a Filter's Tasks first in Active's order, so that a new Filter looks familiar.
32. As a user, I want to drag Tasks into an order of the Filter's own, so that I can plan within that slice.
33. As a user, I want dragging in a Filter to leave Active's order and other Filters' orders alone, so that each list keeps its own plan.
34. As a user, I want Tasks that newly match a Filter to appear after the ones I placed, in Active's order, so that my order isn't shuffled.
35. As a user, I want a Task that left a Filter and comes back to start at the end, so that old places don't resurface unexpectedly.
36. As a user, I want to Close, Revert, open a Task's sheet and Move to Backlog inside a Filter, as in Active, so that I can work from a Filter without switching lists.
37. As a user, I want a Task to leave the Filter as soon as it no longer matches, for example after I change its Tags, so that the Filter stays true.
38. As a user, I want the "+" in a Filter to open the plain Quick Add that adds to Active, so that adding works the same everywhere. I set Tags myself if I want the Task to show in the Filter.
39. As a user, I want an empty Filter to say that no Active Tasks match, so that I know it works.

### Favorites and the bar

40. As a user, I want to mark a Filter as a Favorite, so that it gets its own entry in the Tasks bar.
41. As a user, I want to unmark a Favorite, so that the bar holds only what I use.
42. As a user, I want the bar to read Active · Backlog · Favorites · Filters, so that the lists I plan with come first and the Filters list is always last.
43. As a user, I want Favorites in the bar in the Filters list's order, so that I arrange them in one place.
44. As a user, I want choosing a Favorite to show its Tasks directly, so that it takes one step.
45. As an iPhone or iPad user, I want the bar to scroll sideways when the entries don't fit, so that I can have many Favorites.
46. As a Mac user, I want the toolbar to put entries that don't fit in its overflow, so that the Mac behaves as Mac toolbars do.
47. As a web user, I want the bar to behave as on iPhone and iPad, so that the web app feels the same.
48. As a user, I want Favorites to be the same on every Device, so that I set them up once.

### Devices and Sync

49. As a user, I want my Filters on every Device through Cloud Backing, so that I set them up once.
50. As a user, I want edits to different Filters, or different fields of one Filter, on two Devices to both survive a Sync, so that nothing is lost.
51. As a user, I want a Filter's order changed on two Devices to keep both sides' moves of different Tasks, so that parallel planning merges.
52. As a user, I want each Device to remember the last list I had open, Filters included, so that the app opens where I left it.
53. As a user, I want a Device whose last list was a Filter that has since been Deleted to open Active, so that it never shows a missing list.
54. As a user without Cloud Backing, I want Filters to work fully on my one Device, so that Sync is optional.

## Implementation Decisions

- **Seams**: everything testable sits behind the Tasks store's Filters API in `crates/tasks`, plus the Filters merge hook. Apple and web models are thin over the bindings, as for Tasks today.
- **Query module** (new, in `crates/tasks`, deep):
  - `parse(text)` returns a Query or an error with its position and a short message.
  - A Query can say whether a set of Tags `matches`.
  - It lists the Tags it names, so the UI can mark unknown ones.
  - Grammar: `or := and ('|' and)*`, `and := not ('&' not)*`, `not := '!' not | atom`, `atom := '@' tag | '(' or ')'`. Whitespace between tokens is ignored. Tags follow the rules in `penta-base`.
  - A Query's text is stored as the user typed it and parsed on read.
  - The atom rule is the only place new terms would go later (such as Priority `p1`…`p4`, which reuses the Quick Add spelling), so saved Queries stay valid.
- **Filter file** (ADR-0024): `Filters/<id>.md`, using `penta-base` front matter.
  - `id` is a random ID made like an Item ID.
  - Other fields: `title`, `query`, `favorite` (`true`/`false`), `position` (a fractional key in the Filters list), `updated`, and `places`, a block list of `<task-id> <position>`.
  - An unreadable Query keeps its file. It is shown as an error in the Filters list and matches nothing until it is edited.
- **Merge hook** for `Filters/`:
  - Fields merge three-way: a field changed on one side takes that side; a field changed on both sides takes the newer `updated`.
  - `places` merges per Task ID.
  - A Filter Deleted on one side is gone, as for every Context folder (ADR-0020).
- **Tasks store, Filters API** (also exposed through the UniFFI and wasm-bindgen bindings):
  - **Listing**: list Filters in order, each with its Title, Query text, Favorite flag, match count and any Query error.
  - **Editing**: create (Title, Query) at the end; edit Title and Query; set Favorite; move a Filter before another or to the end; Delete.
  - **Tasks of a Filter**: the Active Tasks its Query matches, in its order, as the same row type Active returns. Placed Tasks come first by `places`; the rest follow in Active's order.
  - **Moving inside a Filter**: move a Task before another in a Filter, or to the end. The first move writes places for every Task shown. Every write drops places of Tasks no longer shown.
  - **Checking a Query**: check a Query text, returning its parse error or the unknown Tags it names. This drives inline errors without saving.
  - Saving refuses an empty Title or an unparsable Query with a typed error.
- **Tags**: Delete a Tag does not touch Filters. Query editing reuses the existing Tag suggestions and input rules.
- **Sync**: `Filters/` becomes one more Sync folder with its merge hook, in the bindings' lists of folders on Apple and the web (ADR-0020).
- **Apple UI**:
  - The bar entries are Active, Backlog, the Favorites, then Filters.
  - On iPhone and iPad they sit in a horizontally scrolling bottom bar in place of today's two-segment picker. On the Mac they sit in the toolbar with its native overflow.
  - The Filters list is a `List` with `onMove` and swipe-to-Delete (`contextMenu` on the Mac), confirmed with `confirmationDialog`.
  - A sheet edits the Title and Query. The Query field offers Tag suggestions and shows errors inline.
  - A Filter's Tasks reuse the Active row and actions, with `onMove` calling the Filter move.
  - The last list is stored per Device as Active, Backlog, the Filters list or a Filter ID.
- **Web UI**: same structure in the web app's Tasks view, which has its own bar. Drag reuses the existing row drag, and Delete is confirmed with a native `<dialog>`.

## Testing Decisions

- Good tests drive public interfaces and check observable results: which Tasks a Filter shows and in what order, file contents after a merge, and errors returned. They never check internals.
- **Query module** (unit tests in its source file; prior art `quick_add.rs`, `tag.rs`):
  - operator binding order, parentheses, optional whitespace
  - exact Tag match, so `work` doesn't match `work/acme`
  - error position and message for typical mistakes (dangling operator, unclosed parenthesis, invalid Tag)
  - the Tags a Query names
- **Tasks store Filters API** (prior art: tests in `store.rs`):
  - Active only; Blocked Tasks and Subtasks matched on their own Tags
  - the order of unplaced Tasks, the first move placing every Task shown, places dropped on write
  - Task leaving and rejoining a Filter, match counts
  - Filter order, Favorites, Delete leaving Tasks untouched
  - Deleted Tag kept in a Query, refusals on save
- **Merge hook** (prior art: `sync.rs` tests, `penta-base` `tags.rs` merge tests): per-field rules, per-Task merge of `places`, symmetric results whichever side is local.
- **Sync** (prior art: the cloud crate's integration Sync tests): the `Filters/` folder Syncs between two Devices.
- **Apple** (prior art: `TasksModelTests.swift`, `AppNavigationTests.swift`):
  - the model's bar entries and Favorites order
  - remembering the last list, and falling back to Active when its Filter is Deleted
  - moving Tasks in a Filter
  - Check the layout by eye with `make screenshot`.
- **Web** (prior art: `TasksModel.test.ts`, `CloudBackingTasks.test.ts`): the same model behaviour, and the Filters folder in web Sync.

## Out of Scope

- Query terms other than Tags: Priority, dates, Blocked, Subtask or Parent relations, text search.
- Filters over the Backlog or Closed Tasks; Filters spanning other Contexts.
- Nested Tag matching (`@work` matching `work/acme`); to be decided when Tag nesting is designed.
- Pre-filling Quick Add with a Filter's Tags.
- Linking to a Filter (`penta://`), since a Filter is no Item.
- A count badge on Favorites in the bar.
- Fixing the Active reorder bug (its own ticket; see Prerequisites).

## Further Notes

- Domain terms (Filter, Query, Favorite, Delete a Filter) are in the Tasks glossary.
- No migration: Devices without Filters simply have an empty `Filters/` folder.
- Commits use `feature: `.
