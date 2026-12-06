# Notes: Markdown Notes in Folders, Searched and Synced

Status: ready-for-agent
**ADRs:** ADR-0014, ADR-0016, ADR-0017, ADR-0019, ADR-0020, ADR-0021, ADR-0028, ADR-0029, ADR-0030, ADR-0031, ADR-0032

## Problem Statement

The Notes Context is a "Coming soon" placeholder. The user writes in Obsidian or Apple Notes instead, apart from their Tasks, Drawings and Books, without the Live Preview Markdown that Task Descriptions already have, and without the app's Cloud Backing. They want to keep written texts in nested Folders that they can also open and edit outside the app, find any of them by a word, and have the same Notes on every Device, without losing a paragraph when two Devices edit one Note.

## Solution

- A **Note** has a **Title** (one line, Inline formatting, may be empty) and a **Body** (Markdown in Live Preview, the same subset and editor as a Task's Description, with **Images**).
- Notes live in **Folders**, nested to any depth, or at the top level. A Folder shows its Folders by name, then its Notes newest-changed first. The top level is no Folder of its own: it shows its Folders, then its Notes, the same way. Folders are real directories under `Notes/`:

  ```
  ▾ Work
    ▾ Plans
        Roadmap
      Weekly review
  ▸ Recipes
    Reading list
    Buy oat milk
  ```
- Notes and Folders can be **Moved** by dragging or "Move to…". **Delete a Folder** Deletes everything in it after a confirmation.
- **Search** finds Notes in any Folder by words in their Title or Body.
- Mac, iPad and web show this tree beside the editor; a Folder expands in place. iPhone pushes the top level, each Folder and the editor as screens; narrow web shows the tree, the editor over it. Search sits in the tree's toolbar, and on iPhone behind a magnifying glass at the top right, as in Books.
- Cloud Backing Syncs Notes with their Folders. A Note follows its Item ID across Moves, and a Body edited on two Devices merges line by line.

## User Stories

### Notes

1. As a user, I want to create a Note in the selected Folder, so that it lands where I am working.
2. As a user, I want a new Note created at the top level when no Folder is selected, so that I can always write.
3. As a user, I want a new Note to open in the editor with its Title focused, so that I can start typing at once.
4. As a user, I want a Note with an empty Title and an empty Body to vanish when I leave it, so that empty Notes don't pile up.
5. As a user, I want my edits saved as I type, without a Save button, so that nothing is lost.
6. As a user, I want to leave the Title empty, so that I can capture a thought quickly.
7. As a user, I want a Note without a Title listed by its Body's first line, so that I still recognise it.
8. As a user, I want a Note whose Title and Body first line are both empty listed as "New Note", so that its row is never blank.
9. As a user, I want to Delete a Note by swiping, from its context menu or with ⌫ on Mac, so that I can clean up in one step.
10. As a user, I want a confirmation before Deleting a Note with a Body, so that I don't lose writing by accident.
11. As a user, I want a Note with an empty Body Deleted without a confirmation, so that discarding a stub is quick.
12. As a user, I want a Deleted Note gone on every Device, so that it doesn't come back.

### Title

13. As a user, I want `*word*`, `**word**` and `` `code` `` in a Title shown formatted, so that it reads like a Task's Title.
14. As a user, I want the Title raw while its field is focused, so that I can edit the markers.
15. As a user, I want the Title formatted in every Notes list and Search result, so that it looks the same everywhere.
16. As a user, I want headings, links and images in a Title to stay literal, so that a Title stays one line.
17. As a user, I want `@work` or `p1` in a Title to stay text, so that Notes have no Quick Add Shortcuts.
18. As a user, I want ⌘B, ⌘I and ⌘E to toggle Inline formatting in the Title, so that it works as in a Task's Title.

### Body

19. As a user, I want the Body edited in Live Preview, every line rendered but the one with the caret, so that it reads clean while I write.
20. As a user, I want headings `#`–`###`, Inline formatting, `- ` and `N. ` lists, links, fenced code blocks and quotes, so that I can structure my writing.
21. As a user, I want Markdown outside that subset to stay literal text, so that nothing I type is lost.
22. As a user, I want lists continued on Return and indented with Tab and Shift-Tab, so that writing lists is fast.
23. As a user, I want ⌘B, ⌘I and ⌘E in the Body, so that I can format without typing markers.
24. As a user, I want links opened on a click or tap, so that I can follow them.
25. As a user, I want the file to keep my text exactly as typed, so that other editors read the same Markdown.
26. As a user, I want the editor to fill the column and scroll, so that long Notes are comfortable to write.
27. As a user, I want the Body rendered in Dark mode legibly, so that it reads at night.

### Images

28. As a user, I want to paste or drop a picture into a Body, so that screenshots sit beside my text.
29. As a user, I want Images shown inline, so that I see them while I read.
30. As a user, I want an Image kept in its Note's Folder, so that the Note's directory reads in Obsidian with its pictures.
31. As a user, I want an Image I removed from the Body Deleted once I leave the Note, so that unused files don't pile up.
32. As a user, I want a Note's Images Deleted with it, so that Deleting leaves nothing behind.
33. As a user, I want an Image another Note still shows kept, so that Deleting one Note never breaks another.
34. As a user, I want a Note's Images Moved with it, unless another Note still shows them, so that its references keep working.

### Folders

35. As a user, I want to create a Folder inside the selected Folder from the Folder tree's toolbar and context menu, so that I can organise my Notes.
36. As a user, I want to create a Folder at the top level, so that I can start a new area.
37. As a user, I want Folders inside Folders at any depth, so that I can organise as finely as I like.
38. As a user, I want to rename a Folder from its context menu, so that I can fix its name.
39. As a Mac user, I want Return on a selected Folder to start renaming it, as in Finder.
40. As a user, I want a Folder name with `/` or starting with `.`, or empty, refused with a reason, so that I know why it can't be used.
41. As a user, I want two Folders in one place never to share a name, whatever the case, so that they are never confused.
42. As a user, I want a Folder to show its Folders by name first, then its Notes newest-changed first, so that I find what I touched last.
43. As a user, I want to expand and collapse Folders in the tree, so that I see only what I need.
44. As a user, I want the Notes in no Folder listed below the top level's Folders, not inside a Folder of their own, so that the tree shows what is on disk.
45. As a user, I want an empty Folder to stay, so that I can prepare a structure before writing.
46. As a user, I want to Delete a Folder from its context menu, so that I can remove a whole area.
47. As a user, I want the confirmation to say how many Notes and Folders it will Delete, so that I know what I lose.
48. As a user, I want Delete a Folder to Delete every Note, Image and Folder in it, so that nothing is left orphaned.
49. As a user, I want the Folders under `Notes/` to be real directories, so that I can browse and edit them in Finder or Obsidian.

### Moving

50. As a user, I want to drag a Note onto a Folder or the top level on Mac, iPad and web, so that I can file it quickly.
51. As a user, I want to drag a Folder onto another Folder or the top level, so that I can restructure.
52. As a user, I want "Move to…" in the context menu of Notes and Folders on every platform, so that I can Move on iPhone too.
53. As a user, I want "Move to…" to show the Folder tree, so that I can pick any destination.
54. As a user, I want Moving a Folder into itself or one of its own Folders refused, so that I can't make a loop.
55. As a user, I want Moving a Folder where one of that name already exists refused with a reason, so that nothing is overwritten.
56. As a user, I want a Moved Note to keep its links and identity, so that nothing referencing it breaks.

### Search

57. As a user, I want to Search all Notes by words in their Title or Body, so that I find a Note without knowing its Folder.
58. As a user, I want Search to ignore case and accents, so that "cafe" finds "Café".
59. As a user, I want Search to match anywhere in a word, so that "graph" finds "paragraph".
60. As a user, I want Search to match the text as typed, so that "word" finds `**word**`.
61. As a user, I want Notes matching in the Title listed before those matching only in the Body, each newest-changed first, so that the likeliest is on top.
62. As a user, I want each result to show its Folder and a snippet around the match, so that I can tell results apart.
63. As a user, I want results updated as I type, so that I can narrow down quickly.
64. As a user, I want "No Results for …" when nothing matches, so that I know the Search ran.
65. As a user, I want to open a result in the editor, so that Search leads straight to the Note.
66. As a Mac, iPad or web user, I want the search field in the toolbar of the tree, so that it is always at hand.
67. As an iPhone user, I want a magnifying glass at the top right that opens the search field above the keyboard, as in Books, so that Search works one-handed.

### Layout

68. As a Mac, iPad or web user, I want the tree of Folders and Notes beside the editor, a Folder expanding in place, so that I can browse and write side by side.
69. As an iPhone user, I want the top level, each Folder and the editor as pushed screens, so that each gets the whole width; New Folder and "+" add to the Folder shown.
70. As a user, I want the Notes Context in its place in the sidebar or tab bar, replacing "Coming soon", so that I reach it like the others.
71. As a user, I want the app to reopen on the Folder and Note I left, so that I can continue where I was.
72. As a user, I want the Notes rows to show the Title and the Body's first line, so that I recognise each Note.
73. As a user, I want the Notes on Mac, iPad, iPhone and web alike, so that I can write anywhere.

### Sync

74. As a user, I want my Notes, Folders and Images Synced with Cloud Backing, so that every Device has the same Notes.
75. As a user, I want an empty Folder to reach every Device, so that my structure is the same everywhere.
76. As a user, I want the cloud to hold the same directories as my Device, so that the cloud copy is browsable too.
77. As a user, I want a Note Moved on one Device and edited on another to end up Moved and edited, so that neither change is lost.
78. As a user, I want a Note Moved to two different Folders on two Devices to end up where the newer Move put it, so that it exists once.
79. As a user, I want a Folder renamed differently on two Devices to end up with the newer name and nothing left behind, so that I don't get duplicates.
80. As a user, I want edits to different lines of one Body on two Devices both kept, so that I never lose a paragraph.
81. As a user, I want the newer version to win where both Devices changed the same lines, so that the Note stays readable Markdown.
82. As a user, I want the newer Title to win when both Devices changed it, so that the Note has one Title.
83. As a user, I want a Folder Deleted on one Device to Delete the Notes only edited inside it on another, so that a Delete wins as everywhere in the app.
84. As a user, I want a Note created in or Moved into a Folder Deleted elsewhere to land at the top level, so that new writing is never lost.
85. As a user, I want Images to follow their Note's Moves on every Device, so that they keep showing.
86. As a user, I want an open Note to stay open when Sync Moves it, so that my writing isn't interrupted.
87. As a user, I want Sync progress and status to cover Notes with the other Contexts, so that I see one Cloud Backing.
88. As a user, I want Drawings, Tasks and Books to Sync as before, so that Notes changes nothing for them.

## Implementation Decisions

- **`penta-notes`, a new Context crate** over `penta-base` (ADR-0017), with no other dependencies. Its store works on a Notes root, through the same file-access seam the Tasks store uses, so tests run on a temporary folder and the web on its storage. Its interface:
  - **list a Folder** (or the top level): its Folders by name, case-insensitively, then rows of its Notes newest `updated` first. A row has the Item ID, the Title, the row preview of the Body (from the Markdown module), the `updated` time and the Folder path.
  - **the Folder tree**: every Folder path, for the sidebar and "Move to…".
  - **create a Note** in a Folder; **read a Note** (Title, Body, Folder); **edit a Note** (Title and Body), which sets `updated`; **Delete a Note**, which releases its Images.
  - **discard if empty**: the client calls it when it leaves a Note; it Deletes a Note with an empty Title and an empty Body.
  - **create**, **rename**, **Move** and **Delete a Folder**. Names are validated in the core: not empty, no `/`, no leading `.`, unique among siblings ignoring case. Moving a Folder into itself or a descendant is refused. Errors are typed, so the clients word the reasons.
  - **count a Folder's contents**, for the Delete confirmation.
  - **Move a Note**: moves its file and the Images only it references, and sets `updated`.
  - **Search**: a query in, results out (Item ID, Title, Folder path, snippet with the match's range, whether the Title matched). It folds case and accents, matches substrings in the raw text, and orders Title matches first, then Body matches, each newest `updated` first. It reads the files on each call; an index comes only if measurements demand it.
  - **Images**: **add an Image** next to a Note, **read an Image**, **release Images**, all as in the Tasks store (ADR-0029) but scoped to the Note's directory.
- **File format** (ADR-0030): `Notes/<Folder path>/<id>.md`, front matter `id`, `title` and `updated` through `penta-base`'s front matter, then the Body. The Folder is the path, never a front matter key. Directories starting with `.` and files that are neither `.md` nor Images are ignored. A `.md` file without an `id` is out of scope; it is skipped, not repaired.
- **The Title is a Title without Quick Add**: Notes parse it with the Markdown module's Title parse only. No Shortcuts are found in it.
- **Line merge in `penta-base`** (ADR-0032): a three-way merge of texts by line, given the base, the two sides and which side is newer. Non-overlapping changes are all kept, and overlapping hunks take the newer side. It is Notes-agnostic, so Descriptions can use it later.
- **The Notes merge hook** in `penta-cloud`: Notes merge three-way. `title` and the path take the side changed since the base, or the newer `updated` when both changed. The Body uses the line merge. Images transfer unmerged. Without a base, the newer side wins whole.
- **Nested paths in Sync** (ADR-0031):
  - The storage interface takes `/`-separated paths relative to its Context folder, lists recursively, and creates and lists empty directories. Each Cloud Provider walks subdirectories itself, WebDAV at Depth 1 per directory. The directory storage, iCloud Drive, WebDAV, Google Drive and OneDrive all implement it.
  - The merge hook gains whether its Context has directories (false by default) and the identity of an Item's bytes (none by default; the Item ID for Notes, the file name for Images). Contexts without them Sync exactly as before.
  - The step machine pairs Items by identity rather than path when the hook gives one. It treats the path as a three-way field against the path remembered at the last Sync, Syncs directories as entries of their own (created, renamed by the Moves inside them, Deleted), and removes a directory left empty by Moves it applied.
  - A Folder deleted on one side Deletes the paired Notes beneath it that the other side only edited. Notes that side created there, or Moved there since the last Sync, are put at the top level instead.
  - The Sync state remembers each Item's path, keyed safely for paths with `/`, on Apple and the web alike.
- **Bindings**: the Notes store and Search are exposed in `penta-bindings` (UniFFI) and in the hand-written wasm bindings (ADR-0014). The web stores `Notes/` with its directories in the Origin Private File System. The web Sync runner lists, reads and writes nested paths.
- **Apple**:
  - `NotesView` shows the tree of Folders and Notes beside the editor, and on iPhone pushes the top level, each Folder and the editor on a stack. It replaces the Notes placeholder tab.
  - The editor reuses `MarkdownEditor` with an `ImageSource` on the Note's directory, and the Inline-formatting Title field without Quick Add.
  - Search is `.searchable` on the Notes list, with `.searchToolbarBehavior(.minimize)` and the search toolbar item at the top trailing on iPhone, as in `BooksView`.
  - Drag and drop uses Item IDs and Folder paths as transferables. "Move to…" is a sheet with the Folder tree.
  - Selection, the last Folder and the last Note are kept per Device.
- **Web**: a Notes view in the shell with the same tree beside the editor, which covers the tree at phone widths. It reuses `DescriptionField` and the Title field without Quick Add, adds a search field in the Notes list's toolbar, and uses native drag and drop plus a "Move to…" dialog.

## Testing Decisions

- **Test external behaviour through the module interfaces only**: give a store, a text or two Device folders, then check what the interface returns and which files exist. Never check internals.
- **Line merge** (`penta-base`, tests in the source file): changes to different lines on both sides kept, the same lines taking the newer side, insertions at one spot from both sides, a deletion against an edit, an empty base, line endings preserved. Prior art: the front matter and Markdown module tests.
- **Notes store** (`penta-notes`, on a temporary folder):
  - create, edit, read and Delete Notes; discard if empty
  - listing order of Folders and Notes; rows with an empty Title
  - Folder create, rename, Move and Delete, with every refusal: bad names, case-insensitive clashes, Moves into a descendant
  - Delete a Folder taking its contents and Images; counting contents
  - Moving a Note with its own Images, and leaving shared ones
  - Search: case and accent folding, substrings, Markdown markers, ordering, snippets and their ranges with emoji
  - ignored files and hidden directories

  Prior art: the Tasks store tests and their Images tests.
- **Sync, end to end** (`penta-cloud`): two Device folders against one directory storage, Synced with `sync_folders`, is the main seam. Cover:
  - a Note, an empty Folder and an Image reaching the other Device
  - a Move against an edit
  - two different Moves of one Note
  - a Folder renamed differently on both sides
  - Body edits on different lines and on the same lines
  - Delete a Folder against an edit inside, and against a Note created inside
  - Drawings and Tasks Syncing unchanged

  Prior art: the multi-Device tests in the native Sync runner and in the Tasks merge hook.
- **Storage contract**: the shared storage tests gain nested paths, recursive listing and empty directories, run against every Cloud Provider's fake and the directory storage. Prior art: the contract test functions that take a storage.
- **Clients**: thin model tests only (`NotesModelTests`, a web `NotesModel.test.ts`, the web `CloudBackingNotes.test.ts` like `CloudBackingTasks.test.ts`), showing that the views call the store and the Sync runner handles nested paths. Check the layout by eye: add `SCREEN=notes` to `make screenshot` for mac, ipad and iphone, in light and Dark mode.

## Out of Scope

- File names derived from the Title, and repairing `.md` files made by hand without an `id` (ADR-0030)
- Tags on Notes, Links between Items, Filters for Notes, pinned Notes
- Markdown beyond ADR-0028's subset: checkboxes, tables, wiki links `[[…]]`, headings below `###`
- Sort options other than newest-changed, and manual order
- A trash or "Recently Deleted"
- Export, sharing, printing, templates
- Line-merging Task Descriptions (the merge is ready for it)

## Further Notes

- The Sync code calls a Context's whole folder a `Folder` (`sync_folders`). Rename that type when nested paths land, so that **Folder** keeps the Notes meaning.
- Glossary terms: **Note**, **Title**, **Body**, **Image**, **Folder**, **Move**, **Delete a Folder** and **Search** (Notes glossary). **Inline formatting** is the Tasks glossary's.
- The emptied-directory rule of ADR-0031 must not remove an empty Folder that was empty before Sync ran (user story 75).
