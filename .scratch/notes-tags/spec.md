# Notes Tags: Notes organised by Tags, not Folders

Status: ready-for-agent
**ADRs:** ADR-0020, ADR-0021, ADR-0023, ADR-0029, ADR-0032, ADR-0035

## Problem Statement

Notes are filed in Folders, so each Note belongs in exactly one place. A Note about two topics has to be filed under one of them and is lost from the other. Tasks and Bookmarks are organised by the app-wide Tags. Notes are not, so one Tag can't gather everything on a topic. Folders also cost a lot of machinery: nested directories in every storage and Cloud Provider, matching Notes by Item ID across paths in Sync, and Move and Delete a Folder in both clients.

## Solution

Notes have no Folders. They are organised by the app-wide Tags only, like Bookmarks. The Notes list is flat, newest-changed first, and can be narrowed to one Tag from a Tag menu. Each row shows its Note's Tags. In the editor, a Tags row below the Title adds and Removes Tags with the app's Tag picker and its suggestions. A Note created while the list is narrowed starts with that Tag. Search still finds Notes by Title and Body, across all Notes. Delete a Tag in Settings Removes the Tag from Notes too. Each Note is one flat file, Images beside it. Sync merges a Note's Tags as a set. Storage and Sync become flat again. There is no data migration: Notes left in subdirectories are ignored.

## User Stories

### Organising

1. As a user, I want to put Tags on a Note, so that I can organise it by topic.
2. As a user, I want a Note to carry several Tags, so that a Note about two topics is found under both.
3. As a user, I want Notes' Tags to be the same app-wide Tags as on Tasks and Bookmarks, with their Tag Colors, so that one Tag organises everything.
4. As a user, I want no Folders in Notes, so that I never have to decide where a Note belongs.
5. As a user, I want a Note without Tags to be a normal Note, so that I can write first and organise later.

### The list

6. As a user, I want all Notes in one list, newest-changed first, so that what I worked on recently is on top.
7. As a user, I want each row to show its Note's Tags as Tag pills in their Tag Colors, so that I see how a Note is organised without opening it.
8. As a user, I want a Tag menu in the list's toolbar offering "All Notes" and every Tag a Note carries, so that I see one topic at a time.
9. As a user, I want narrowing to `work` to show only Notes tagged exactly `work`, not `work/meetings`, so that Tags behave as they do on Bookmarks.
10. As a user, I want the Tag menu hidden while no Note carries a Tag, so that the toolbar stays clean.
11. As a user, I want the narrowing to drop back to "All Notes" when its Tag no longer exists on any Note, so that I'm never left with an empty list and no reason.
12. As a user, I want a Note I create while narrowed to `work` to start with the Tag `work`, so that it stays in the list I'm looking at.
13. As a user, I want a Note created under "All Notes" to start without Tags, so that nothing is tagged by surprise.

### Editing Tags

14. As a user, I want a Tags row below a Note's Title in the editor, so that I see and change its Tags where I write.
15. As a user, I want to add a Tag with the app's Tag picker, with suggestions from my existing Tags, so that I reuse Tags rather than mistyping new ones.
16. As a user, I want to create a new Tag from the picker, so that I can start a topic from a Note.
17. As a user, I want to Remove a Tag from a Note in the Tags row, so that I can reorganise.
18. As a user, I want invalid Tags (not lowercase letters, digits, `-` and `/`) refused, so that Tags stay the same everywhere.
19. As a user, I want changing a Note's Tags to count as a change to the Note, so that it moves to the top of the list like any edit.
20. As a user, I want `#word` in a Body to stay plain text, so that writing never tags a Note by accident.
21. As a user, I want a Note with Tags but an empty Title and Body to still be discarded when I leave it, so that no empty Notes pile up.

### Search

22. As a user, I want Search to find Notes by words in their Title or Body, ignoring case and accents, with Title matches first, as before.
23. As a user, I want Search to cover all Notes even while the list is narrowed to a Tag, so that I find a Note whatever its Tags.
24. As a user, I want clearing Search to show the narrowed list again, so that I return to where I was.

### Tags app-wide

25. As a user, I want a Tag I put on a Note to appear in Manage Tags, so that it can be coloured and Deleted like any Tag.
26. As a user, I want Delete a Tag in Settings to Remove the Tag from every Note, so that Tags behave the same everywhere.
27. As a user, I want a Tag Removed from my last Note to keep existing until I Delete it, so that it behaves as on Tasks and Bookmarks.
28. As a user, I want a Note's Tags suggested in Tasks' and Bookmarks' Tag pickers too, so that one set of Tags serves the whole app.

### Images

29. As a user, I want Images pasted into a Body to keep working, so that losing Folders costs me nothing.
30. As a user, I want an Image Deleted with its Note, or once no Body shows it, as before.

### Sync

31. As a user, I want Tags added to a Note on two Devices to both be kept, so that organising on my iPhone and my Mac at once loses nothing.
32. As a user, I want a Tag Removed from a Note on one Device to stay Removed after Sync, even if another Device added a different Tag, so that a Remove isn't undone.
33. As a user, I want Tags changed on one Device and the Body edited on another to both be kept, so that edits don't undo each other.
34. As a user, I want a Tag added on a Note to reach `Tags/tags.json` on every Device, so that Manage Tags is the same everywhere.
35. As a user, I want the cloud to hold my Notes as flat `<id>.md` files with their Images, so that the cloud mirrors my Device.

### Clients

36. As a user on the Mac, iPad or iPhone, I want Tags on Notes to work the same, so that every device behaves alike.
37. As a user of the web app, I want the same Tags, narrowing and Tags row as on Apple devices, so that both clients agree on the file layout.
38. As a user on the iPad and Mac, I want the Notes sidebar of Folders gone, so that the list of Notes takes its place.

### No migration

39. As a user, I want the change to need no migration, so that nothing runs over my files.
40. As a user, I want Notes left in a subdirectory of `Notes/` ignored instead of breaking the app or Sync, so that a stray directory is harmless.

## Implementation Decisions

- **File format** (ADR-0035, superseding ADR-0030's Folders): each Note is `Notes/<id>.md`. Its front matter holds `id`, `title`, `updated` and, when it has any, `tags` (a list, in the order added, no duplicates). Its Images sit beside it as `Notes/<random-id>.<ext>` (ADR-0029). Directories inside `Notes/` are ignored by the store and by Sync.
- **Notes store (`penta-notes`)**: the Folder module and every Folder operation go: `folders`, `create_folder`, `rename_folder`, `move_note`, `move_folder`, `delete_folder`, `count`, and `FolderError`. Changes and additions:
  - **create** takes the Tags to start with (empty or the narrowed Tag) instead of a Folder.
  - **list** returns all Notes, newest-changed first, optionally narrowed to exactly one Tag (as Bookmarks' `list_tagged`). Rows carry their Tags.
  - **read** returns the Note's Tags.
  - **add_tag** / **remove_tag** for one Note: they validate the Tag, bump `updated`, and register an added Tag in the Tags file through the base `TagStore` (ADR-0023).
  - **remove_tag_everywhere** Removes a Tag from every Note, for Delete a Tag.
  - **tags_in_use**: the Tags any Note carries, for the Tag menu.
  - **search** is unchanged and ignores narrowing.
  - **discard_if_empty** still discards a Note with empty Title and Body, whatever its Tags.
  - **Images** are looked up beside the flat Note. Their reference counting covers all Notes, not one Folder's.
- **Notes merge (`penta-notes` sync)**: `tags` merges as a set against the base, as Tasks' `sets` do. Added on either side means kept, Removed on either side means gone. Without a base, the sides are united. Other properties and the Body merge as today (ADR-0032).
- **Flat Sync (`penta-cloud`)**: the nested-path support of ADR-0031 is removed. That covers:
  - the merge hook's `has_directories`;
  - storages and Cloud Providers walking subdirectories and keeping empty directories (WebDAV back to one Depth 1 listing);
  - the local directory walk;
  - Sync pairing Notes by Item ID across paths;
  - the paths recorded in the Sync state.

  Notes Sync like Bookmarks and Tasks: flat files, paired by name, merged by the Notes hook. Subdirectories of the cloud `Notes/` folder are left alone, as Drawings' are.
- **Bindings (`penta-bindings`, UniFFI)**: Notes drop the Folder types and functions and gain the Tag calls above. `ListedNote` and `Note` carry `tags`.
- **Web bindings (`penta-web`)**: the same changes, in the `addTag` / `removeTag` / `removeTagEverywhere` style of Bookmarks.
- **Web Sync**: `FileFolder` loses its `nested` mode, and the web runner and Sync state handle flat Notes only.
- **Delete a Tag**: wherever Bookmarks' `removeTagEverywhere` is called before Tasks' `deleteTag`, Notes' is called too. On Apple that is Manage Tags, on the web `tasks.onTagDeleted`. Tasks' `deleteTag` stays last because it forgets the Tag.
- **Apple (`NotesView`, `NotesModel`)**:
  - The Folder sidebar, Folder rows, Move and Delete a Folder go.
  - The list takes a Tag menu (`Menu`/`Picker` as in `BookmarksView`, hidden while no Note carries a Tag) and shows `TagPill`s on rows.
  - The editor shows a Tags row under the `TitleField`, opening the app's existing `TagPicker`.
  - The model keeps the narrowed Tag and passes it to create.
  - `.searchable` replaces the list while searching, as in Bookmarks.
  - The iPad and Mac split view keeps list and editor.
- **Web (`NotesView`, `NotesModel`)**: `FolderDialogs`, `FolderDrag` and `FolderRows` go. The view gets the Tag menu, row Tags and the editor Tags row, reusing the Bookmarks / Tasks Tag picker and pills.
- **Docs**: ADR-0035 records the decision. The Notes glossary and the Glossary Map are updated already. The Notes crate's module docs and the Notes screenshot/sample data drop Folders.

## Testing Decisions

- Test only what is seen from outside: store calls and their results, merged bytes, files reaching another Device, model state. Never private helpers.
- **Notes store** (Rust, on a temporary folder):
  - create with and without a Tag;
  - add/remove Tag (validation, `updated` bumped, order kept, no duplicates);
  - list order and exact-Tag narrowing (`work` vs `work/meetings`);
  - `tags_in_use`;
  - `remove_tag_everywhere`;
  - Tags registered in the Tags file;
  - Search unaffected by Tags;
  - `discard_if_empty` with Tags;
  - Images beside flat Notes;
  - a Note in a subdirectory ignored.

  Prior art: Bookmarks store Tag tests (`list_tagged`, `remove_tag_everywhere`) and the existing Notes store tests.
- **Notes merge** (Rust, bytes in, bytes out): Tags added on both sides united, a Remove against an add elsewhere, Tags against a Body edit, no base. Prior art: Tasks' `tags_and_blocked_by_added_on_two_devices_are_both_kept` and the Notes merge tests.
- **Sync, end to end** (`penta-cloud`, two Device folders against a directory storage):
  - a tagged Note with an Image reaching the other Device;
  - Tags changed on both Devices;
  - a stray subdirectory left alone;
  - the other Contexts Syncing unchanged.

  The nested-path tests (storage conformance, WebDAV walk, Moves, Delete a Folder) are deleted with the code they test. Prior art: the Notes and Bookmarks multi-Device Sync tests.
- **Bindings**: one test each that a tagged Note round-trips through UniFFI and `penta-web`. Prior art: `a_note_written_through_the_bindings_is_listed`.
- **Web model** (Vitest): narrowing, create while narrowed, Tags row add/remove, Search ignoring narrowing, Delete a Tag reaching Notes. Prior art: `NotesModel.test.ts`, `BookmarksModel` tests, `TasksModel.test.ts` `deleteTag`.
- **Apple model** (XCTest): the same model behaviour. Prior art: `BookmarksModelTests`, `NotesModel` tests.
- **Screens**: check the Notes list and editor by eye with `make screenshot` on mac, ipad and iphone.

## Out of Scope

- Migrating Notes out of existing Folder directories, or putting Tags on existing Notes.
- Inline `#tags` in a Body.
- Tag hierarchy in narrowing (`work` matching `work/meetings`).
- An "Untagged" entry in the Tag menu.
- Narrowing by more than one Tag, or Queries / Filters for Notes.
- Links between Items and pinned Notes.

## Further Notes

- Subdirectories already in `Notes/`, locally or in the cloud, are not deleted: they are only ignored. Notes in them are moved by hand if wanted.
- No existing Note carries Tags, so `Tags/tags.json` needs no backfill.
