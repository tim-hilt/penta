# Rename a Tag in Settings

Status: ready-for-agent
**ADRs:** ADR-0023, ADR-0027, ADR-0036, ADR-0045

## Problem Statement

A Tag's name can't be changed. To fix a typo like `wrok`, or to move to a better name, the user has to put the new Tag on every Item by hand, edit every Filter's Query and Group by, and then Delete the old Tag. Along the way the Tag Color and Relevance are lost, and so is each Group's Manual order. Two Tags that mean the same thing can't be combined into one.

## Solution

Manage Tags in Settings offers **Rename…** for each Tag. It opens a text field filled with the Tag's name. Confirming moves the Tag to the new name everywhere:
- on every Task, Note and Bookmark
- in every Filter's Group by, keeping that Group's Manual order
- in every Query that names it exactly

The Tag keeps its Tag Color and Relevance. If the new name is already a Tag, the user is asked "Merge 'wrok' into 'work'?". Merging leaves one Tag with the existing Tag's Tag Color and the sum of both Relevances. A plain rename needs no confirmation, since it can be renamed back.

## User Stories

### Starting a Rename

1. As a user on iPhone and iPad, I want "Rename…" in the dialog that opens when I tap a Tag in Manage Tags, so that it sits beside Change Color and Reset to 0.
2. As a user on the Mac, I want "Rename…" in a Tag's context menu, so that I can rename without a touch screen.
3. As a user of the web app, I want a Rename button on each Tag's row, so that I can rename without context menus.
4. As a user, I want the text field to start with the Tag's current name, so that fixing a typo takes one keystroke.
5. As a user, I want characters a Tag can't contain refused as I type, so that I can't enter an invalid name.
6. As a user, I want the confirm button disabled while the name is empty, invalid or unchanged, so that a Rename always changes something.
7. As a user, I want Cancel to leave everything as it was, so that backing out is safe.
8. As a user, I want a plain rename to happen without another confirmation, so that a quick fix stays quick; I can rename it back.

### What a Rename changes

9. As a user, I want every Task carrying the Tag to carry the new name instead, so that I don't retag Tasks by hand.
10. As a user, I want every Note carrying the Tag to carry the new name, so that Notes stay organised by it.
11. As a user, I want every Bookmark carrying the Tag to carry the new name, so that Bookmarks stay organised by it.
12. As a user, I want the new name to sit where the old one was among an Item's Tags, so that the order of its Tags stays as it was.
13. As a user, I want the Tag to keep its Tag Color, so that it looks the same after renaming.
14. As a user, I want the Tag to keep its Relevance, so that it stays where it was in every list of Tags.
15. As a user, I want a Rename not to count as putting the Tag on Items, so that its Relevance isn't raised.
16. As a user, I want every Query naming the Tag exactly (`@wrok & !@x`) rewritten to the new name (`@work & !@x`), so that my Filters keep matching the same Tasks.
17. As a user, I want the rest of a Query left exactly as I typed it, so that its spacing and parentheses don't change.
18. As a user, I want Wildcards (`@wr*`) left as they are, so that a pattern I wrote isn't changed behind my back.
19. As a user, I want the Tag renamed in every Filter's Group by, at its place there, so that my Groups stay in their order.
20. As a user, I want a renamed Group to keep its Manual order, so that my arrangement isn't lost.
21. As a user, I want only the exact Tag renamed, never `work/project-x` when I rename `work`, so that a Rename does what it says.
22. As a user, I want the old name gone from Manage Tags and from Tag suggestions, so that nobody reuses it by accident.
23. As a user, I want the renamed Tag shown at once in Manage Tags, in rows and in details, so that I see the result.

### Merging

24. As a user, I want renaming onto an existing Tag to ask "Merge 'wrok' into 'work'?", so that I don't merge Tags by accident.
25. As a user, I want confirming to leave one Tag with the new name, so that two Tags meaning the same thing become one.
26. As a user, I want the merged Tag to keep the existing Tag's Tag Color, so that the Tag I renamed onto doesn't change its look.
27. As a user, I want the merged Tag's Relevance to be the sum of both, so that it reflects every time either was used.
28. As a user, I want an Item carrying both Tags to carry the new name once, in the place of whichever came first, so that no Item lists a Tag twice.
29. As a user, I want a Filter grouped by both Tags to keep one Group, where the existing Tag was in its Group by, so that I don't get two Groups for one Tag.
30. As a user, I want that Group to keep the existing Tag's Manual order, with Tasks only in the old Group added at its end in their order, so that my arrangement survives the merge.
31. As a user, I want a Query naming both to be rewritten word for word (`@wrok | @work` → `@work | @work`), so that the rewrite stays predictable.

### Sync and safety

32. As a user, I want a Rename to reach my other Devices through Sync, so that the new name is used everywhere.
33. As a user, I want the old Tag to come back, grey, on an Item another Device put it on at the same time, so that work done elsewhere is never silently undone.
34. As a user, I want an interrupted Rename to leave the new Tag with its Tag Color and Relevance, so that renaming again finishes the job without losing anything.
35. As a user, I want repeating an interrupted Rename to merge whatever is left of the old name, so that I end up with one Tag.

## Implementation Decisions

- **Tags (`penta-base`)**: `Tags` gets `rename(old, new, updated)`. It does nothing if `old` is unknown, `new` is invalid, or the two are equal.
  - If `new` is unknown, it takes `old`'s Tag Color and Relevance, with `updated` set to the given time.
  - If `new` is known, this is a merge: `new` keeps its Tag Color and `updated`, and its Relevance becomes the sum of both.
  - `old` is forgotten.
  - A merge raises Relevance by `old`'s count, which the delta merge (ADR-0036) carries correctly. The removal of `old` Syncs like a Delete (ADR-0045).
- **Tag lists (`penta-base` `tag` module)**: `rename_in(tags, old, new)` gives an Item's Tags with `new` in the place of `old`, keeping one copy of `new` where the first of the two was. It is used by every Context.
- **Query (Tasks `query` module)**: `rename_tag(text, old, new)` rewrites each `@old` term whose name is exactly `old`, leaves Wildcards untouched, and keeps every other character of the text. It works on the typed text and never reformats it.
- **Tasks store**: `rename_tag_everywhere(old, new)` does two things:
  - It puts `new` in place of `old` on every Task file and saves each changed file with a new `updated`, like Delete's removal.
  - In every Filter file it:
    - rewrites the Query with `rename_tag`
    - renames the Tag in the Group by with `rename_in`
    - moves `old`'s Group places to `new`. On a merge it keeps `new`'s places and appends the Tasks only in `old`'s Group, in their order.

  It neither raises Relevance nor adds `old` back to the Tags while it runs.
- **Notes and Bookmarks stores**: each gets `rename_tag_everywhere(old, new)`, beside its `remove_tag_everywhere`, with the same rules for Items.
- **One Rename above the Contexts**: the UniFFI and wasm-bindgen bindings each offer a single `rename_tag(tasks, notes, bookmarks, old, new)`. Its order is fixed:
  1. `Tags::rename` in the Tags file, so that the Tag Color and Relevance are safe before any Item changes.
  2. The Tasks, Notes and Bookmarks stores' `rename_tag_everywhere`.

  If it is interrupted, Items still carrying `old` bring it back, grey and at 0 (ADR-0023). Renaming again then merges it into `new` with nothing lost. The UI never orders these steps itself, unlike Delete a Tag today.
- **Errors**: an invalid or unchanged `new`, or an unknown `old`, is refused with the bindings' existing invalid-input error, and nothing changes.
- **Merge detection**: the UI asks for confirmation when the new name is among the listed Tags. The core merges either way.
- **Apple UI (`ManageTagsView`)**:
  - "Rename…" goes in the iOS tap dialog and in the Mac context menu.
  - It opens an `.alert` with a `TextField` that starts with the name. Typed text goes through the existing forbidden-character stripping, and the confirm button is disabled while the name is invalid or unchanged.
  - A merge first asks with a `confirmationDialog` "Merge 'old' into 'new'?" with "Merge" and Cancel.
  - Afterwards the Tasks, Notes and Bookmarks models reload their Tags and Items.
- **Web UI (`ManageTagsPage`)**:
  - A Rename button on each row opens a native `<dialog>` with an input that starts with the name, following `deleteTagDialog`. The input refuses forbidden characters and the confirm button is disabled the same way as on Apple.
  - A merge asks in the same dialog before applying.
  - Afterwards the page and every model refresh.

## Testing Decisions

- Good tests drive public interfaces and check what can be observed: listed Tags with Tag Color and Relevance, the Tags on Items, a Filter's Query text, Group by and Group order. They never check internal structure.
- **`Tags`** (unit tests in the source file, prior art: the existing tests in the `tags` module):
  - a rename carries Tag Color and Relevance
  - a merge keeps the target's Tag Color and sums the Relevances
  - an unknown old name, an invalid new name or an equal new name changes nothing
  - a rename merged against another Device's version of the file (Delete-like for `old`, Add for `new`)
  - repeating after a re-added grey `old` merges with nothing lost
- **`rename_in`** (prior art: `set_exactly` tests in the `tag` module): the new name in place, deduplication at the first position, and Tags without `old` unchanged.
- **Query `rename_tag`** (prior art: the `query` module's tests):
  - exact terms are rewritten
  - Wildcards, `work/x` when renaming `work`, `@due` and spacing are kept
  - the rewritten text parses to the expected Query
- **Tasks store** (prior art: the Delete a Tag tests in the store and in the Filters store):
  - Open Tasks get the new name with a new `updated`
  - Queries and Group bys are rewritten
  - a renamed Group keeps its places, and a merged Group appends the old-only Tasks
  - Relevance isn't raised
  - repeating is safe
- **Notes and Bookmarks stores** (prior art: their `remove_tag_everywhere` tests): Items get the new name, deduplicated on a merge.
- **Bindings** (prior art: the Delete a Tag test in the Tasks bindings): one `rename_tag` reaches Tasks, Notes, Bookmarks and Filters, and keeps the Tag Color and Relevance.
- **Sync** (prior art: the Delete a Tag tests in the cloud crate's sync tests): a Rename on one Device reaches the other. When the other Device puts the old Tag on a Task at the same time, that Task keeps the old Tag, grey.
- **Apple** (prior art: `TasksModelTests`, `NotesModelTests`, `BookmarksModelTests`): renaming and merging through the models. Check the layout by eye with `make screenshot`.
- **Web** (prior art: `TasksModel.test.ts`, the Manage Tags page tests): the model behaviour, the Rename dialog's disabled states and the merge question.

## Out of Scope

- Renaming from the CLI, the Tag pickers or the Command Menu
- Renaming nested Tags together (`work` → `job` leaving `work/x` alone)
- Rewriting Wildcards in Queries, or simplifying Queries after a merge
- Tag IDs, or recording renames for Sync (ADR-0045)
- Undoing a merge
- Fixing Delete a Tag's step order, which the UI drives today and which differs between Apple and web

## Further Notes

- Domain terms (Rename a Tag, merge, Tag Color, Relevance) are in the App glossary.
- Commits use `feature: `: no data format changes.
