# Manage Tags: Tag Colors and Delete a Tag in Settings

Status: ready-for-agent
**ADRs:** ADR-0020, ADR-0021, ADR-0023

## Problem Statement

Tags are all one faint grey, so the user can't tell them apart at a glance. A Tag can't be gotten rid of except by Removing it from each Task by hand, Closed Tasks included. Nowhere shows which Tags exist. A Tag disappears as soon as no Item carries it, and finding the known Tags means reading every Task.

## Solution

Settings get a **Tags** section with one entry, **Manage Tags**. It opens a page listing every Tag alphabetically, each in its Tag Color. Tapping a Tag offers **Change Color** (the system color picker), **Default Color** (the current grey) and **Reset to 0** (iOS: an action dialog). Swiping a Tag left (iOS, its only swipe action), right-clicking it (Mac) or pressing its Delete button (web) offers **Delete**. After a confirmation, this Removes the Tag from every Item, Open or Closed, and forgets its Tag Color. Task rows and the Task details draw each Tag's name in its Tag Color.

Tags are kept apart from the Items in one Synced file (ADR-0023). A Tag lives from when it is first put on an Item until it is Deleted, even if no Item carries it any more. A one-off Python script adds the Tags already carried by Tasks.

## User Stories

### Settings

1. As a user, I want a Tags section in Settings, so that I find Tag management in one place for the whole app.
2. As a user, I want the section's single entry "Manage Tags" to open a page of its own, so that Settings stay short.
3. As a user, I want the page to list every Tag, so that I see all the Tags I have.
4. As a user, I want Tags no Item carries any more to be listed too, so that a Tag I stopped using isn't lost.
5. As a user, I want the Tags sorted alphabetically, so that I find one quickly.
6. As a user, I want each Tag's name drawn in its Tag Color, so that I see how it looks before opening it.
7. As a user, I want `work/project-x` shown as one flat row, so that the list stays simple.
8. As a user, I want the page to say "No Tags" when there are none, so that an empty page isn't mistaken for a failure.
9. As a user on the Mac, I want the page inside the Settings window, with a way back, so that it works like the rest of Settings.
10. As a user on iPhone and iPad, I want the page pushed inside the Settings sheet, so that "Done" still closes Settings.

### Tag Color

11. As a user, I want tapping a Tag to offer a Change Color that opens the system color picker, so that I can give it any color.
12. As a user, I want the new Tag Color shown immediately in the list and in the Tasks, so that I see the result.
13. As a user, I want a "Default" choice, so that I can return a Tag to the standard grey.
14. As a user, I want a new Tag to start in the default grey, so that nothing changes until I pick a color.
15. As a user, I want the default grey to adapt to Dark mode, so that uncolored Tags stay readable.
16. As a user, I want a picked Tag Color shown as I picked it, in Light and Dark mode, so that it means the same everywhere.
17. As a user, I want a Tag Color to be the same on every Device, so that my Tags look alike on the Mac, iPad, iPhone and web.
18. As a user, I want a Tag Color to belong to the Tag in every Context, so that Notes and Bookmarks show it the same way once they carry Tags.

### Showing Tags

19. As a user, I want each Tag in a Task row drawn in its Tag Color, so that I recognise Tasks by their Tags at a glance.
20. As a user, I want the Tags in a row still on one line, by name, without chips, so that rows stay compact.
21. As a user, I want each Tag in the Task details drawn in its Tag Color, so that the details match the list.
22. As a user, I want Tag suggestions while typing to include Tags no Item carries any more, so that I reuse my Tags instead of retyping them.
23. As a user, I want Tag suggestions to appear instantly however many Closed Tasks I have, so that typing never lags.

### Delete a Tag

24. As a user on iPhone and iPad, I want to swipe a Tag left to reveal a red Delete, so that it works like Mail and Reminders.
25. As a user on the Mac, I want Delete in a Tag's context menu, so that I can Delete without a touch screen.
26. As a user of the web app, I want a Delete button on each Tag's row, so that I can Delete without swipes or context menus.
27. As a user, I want to confirm with "Delete 'work'? It is Removed from every Item.", so that I don't lose a Tag by accident.
28. As a user, I want Cancel to leave everything as it was, so that backing out is safe.
29. As a user, I want a Deleted Tag Removed from every Item carrying it, Open or Closed, so that it doesn't return through an old Task.
30. As a user, I want a Deleted Tag's Tag Color forgotten, so that a Tag with the same name typed later starts grey.
31. As a user, I want the History left as it is after a Delete, so that my analysis data stays intact.
32. As a user, I want the Delete to reach my other Devices through Sync, so that the Tag is gone everywhere.
33. As a user, I want a Tag that another Device put on a Task while I Deleted it to come back, grey, on that Task only, so that my fresh work is never silently undone.

### Existence and Sync

34. As a user, I want a Tag to exist from the moment I first put it on an Item, so that I never have to create Tags separately.
35. As a user, I want a Tag to keep existing after I Remove it from its last Item, so that it stays suggested and keeps its Tag Color.
36. As a user, I want a Tag found on an Item that the app doesn't know (Synced from an older version, or edited by hand) added in grey, so that every Tag I see can be managed.
37. As a user, I want Tag Colors changed on two Devices to settle on the newer one, so that both Devices end up alike.
38. As a user, I want a Delete to win over a Tag Color changed on another Device, so that a Deleted Tag doesn't come back because of a color.
39. As a user, I want the Tags kept in a plain file next to my Context folders, so that I can read and back it up myself.

### Migration

40. As the user, I want a script that adds every Tag my Tasks carry today, so that the list is complete after updating.
41. As the user, I want to run it over SSH on the Raspberry Pi that holds my WebDAV data, so that I migrate the one copy every Device Syncs from.
42. As the user, I want it to need only Python 3's standard library, so that it runs alike on macOS and Linux without other tools.
43. As the user, I want it to Remove invalid Tags from the Task files, so that no stale data stays in my Items.
44. As the user, I want running it twice to change nothing, so that I can rerun it safely.
45. As the user, I want it to keep the Tags and Tag Colors already in the Tags file, so that it never undoes my choices.
46. As the user, I want it never to leave a half-written file, so that a crash can't corrupt my data.
47. As the user, I want it to print how many Tags it added and how many Task files it cleaned, so that I know what it did.

## Implementation Decisions

- **Tags module in `penta-base`** (deep module, next to the existing Tag validation). It owns the Tags file and offers:
  - listing every Tag with its Tag Color, alphabetically
  - listing the Tags starting with a prefix
  - the Tag Color of a Tag
  - setting a Tag Color, or resetting it to Default
  - adding Tags (a Tag already known is left as it is)
  - forgetting a Tag
  - the merge of two versions of the Tags file

  It knows nothing about Items.
- **Tags file:** `Tags/tags.json`, beside the Context folders (Documents on Apple, the Origin Private File System on the web, `penta/Tags` in the cloud), written with `penta-base`'s own JSON. The shape is one object per Tag name with an optional `color` (`#rrggbb`, sRGB) and an `updated` time in the same format as a Task's `updated`. No `color` means Default:

  ```json
  { "tags": { "home": { "updated": "…" }, "work": { "color": "#d0021b", "updated": "…" } } }
  ```

- **Merge** is three-way per Tag against the file at the last Sync:
  - A Tag only one side added is kept.
  - A Tag Deleted on one side is gone, even if its Tag Color changed on the other.
  - A Tag Color changed on both sides takes the newer `updated`.
  - Without a base, both sides' Tags are kept, and differing Tag Colors take the newer `updated`.
- **Sync:** `Tags/` is one more Sync folder with this merge hook, in the bindings' list of folders on Apple and on the web (ADR-0020).
- **Tasks store:**
  - Adding a Tag to a Task, creating a Task with Tags and saving an edit all add the Tag to the Tags.
  - Reading a Task file that carries an unknown Tag adds it: launch reads only changed files, so this costs nothing extra.
  - The prefix lookup reads the Tags, never the Task files.
  - The store gets a **Remove everywhere** operation: it Removes a Tag from every Task file, Open or Closed, saving each changed file with a new `updated`. The History is not touched.
- **Delete a Tag** is one operation in the bindings, above the Contexts: Remove the Tag from every Context's Items (today only Tasks), then forget it in the Tags. Removing before forgetting means a crash in between leaves the Tag known, so Delete can simply be repeated.
- **Bindings (UniFFI and wasm-bindgen):** a Tags API offering:
  - list (name and Tag Color)
  - set Tag Color
  - reset to Default
  - Delete a Tag

  Rows and Task details get each Tag's Tag Color. Tag Colors cross the boundary as `#rrggbb`, or none for Default.
- **Apple UI:**
  - A Tags section in the Settings view whose `NavigationLink` "Manage Tags" opens a `List` of Tags. Each row is a `ColorPicker` labelled with the Tag in its Tag Color.
  - `swipeActions` on the trailing edge (iOS) and a `contextMenu` (Mac) give Delete, which a `confirmationDialog` confirms. A "Default" control resets the Tag Color.
  - The Mac Settings window wraps its form in a `NavigationStack`.
  - Task rows build the Tags line from separately colored `Text`s on one line. Default is `.tertiary`, a picked Tag Color is used as it is.
- **Web UI:**
  - The Settings dialog gets a Tags section whose "Manage Tags" opens a subpage with a back button.
  - Each row has the Tag in its Tag Color, an `<input type="color">`, a Default button and a Delete button. Delete is confirmed by a native `<dialog>`.
  - `.task-tags` draws each Tag in its own span and color.
- **Migration script** `scripts/migrations/migrate-tags.py`:
  - Python 3.9+, standard library only. Invocation: `python3 scripts/migrations/migrate-tags.py <folder holding Tasks/>`.
  - Reads every `Tasks/*.md` front matter. Removes invalid Tags from `tags:` (same rules as `penta-base`), updating only `tags` and `updated` in changed files. Adds every valid Tag, grey, to `Tags/tags.json`, keeping existing entries.
  - Writes through a temporary file and rename, and prints the counts.
  - It is independent of the app: no shared fixtures, not part of `make check`, and its usage text describes only its argument and effect.
  - It is deleted in a later release.

## Testing Decisions

- Good tests drive the public interface and assert observable results (listed Tags, file contents after a merge, a Task's Tags after Delete), never internal structure.
- **`penta-base` Tags module** (unit tests in the source file, prior art: `tag.rs`, `front_matter.rs`, `json.rs`):
  - listing, sorting, prefix lookup
  - setting and resetting Tag Colors
  - forgetting, and adding an already-known Tag
  - every merge rule above, including symmetric winners whichever side is local
- **Tasks store** (prior art: the tests in `crates/tasks/src/store.rs` and `sync.rs`):
  - adding a Tag adds it to the Tags
  - an unknown Tag in a read file is added
  - the prefix lookup still finds a Tag no Task carries any more
  - Remove everywhere reaches Closed Tasks and leaves the History alone
- **Bindings:** Delete a Tag Removes the Tag from every Task and forgets it; Tag Colors round-trip as `#rrggbb`.
- **Sync** (prior art: `crates/cloud/tests/integration/sync.rs`): the Tags folder Syncs and merges between two Devices, including Delete on one Device while another adds the Tag to a Task.
- **Apple** (prior art: `TasksModelTests.swift`, `AppearanceTests.swift`): the model lists Tags, sets a Tag Color and Deletes a Tag. Check the layout by eye with `make screenshot`.
- **Web** (prior art: `TasksModel.test.ts`, `Appearance.test.ts`): the same model behaviour, and the subpage's rows and confirmation.
- **Migration script:**
  - `unittest` tests inside the script, run with `--test`, on temporary folders: added Tags, kept Tag Colors, invalid Tags Removed, rerun changes nothing.
  - Not wired into `make check`.

## Out of Scope

- Renaming a Tag
- Creating a Tag in Settings
- Showing nested `a/b` Tags as a tree
- Tags on Notes, Bookmarks, Drawings and Books (the model is ready for them; there is no UI)
- Fixed palettes or Dark-mode variants of picked Tag Colors
- Showing how many Items carry a Tag

## Further Notes

- Domain terms (Tag, Tag Color, Delete a Tag, Remove) are in the App glossary.
- Migration on the user's setup:
  1. Quit the app.
  2. Run the script on the Raspberry Pi against the WebDAV `penta` folder.
  3. Update the app and Sync.

  Devices without Cloud Backing pick up Tags as they read Tasks carrying them.
- Commits use `feature: `: old data keeps working, and only the Tag list is incomplete until migrated.
