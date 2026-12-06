# Command Menu: find any Item and run any Command from one field

Status: ready-for-agent
**ADRs:** ADR-0001, ADR-0014, ADR-0017, ADR-0018, ADR-0023, ADR-0025, ADR-0038 (themes-are-two-colours-per-variant)

## Problem Statement

Doing anything outside the current Context takes several steps. To capture a Task while reading a Note, the user has to switch to Tasks, open the New Task sheet, type and go back. To find something, the user has to know its Context first, because each Context has its own Search: Notes Search, Bookmarks Search and Library Search. Changing the Theme means a trip into Settings. Nothing is a keystroke away, so the app feels slower than the user's thinking.

## Solution

The **Command Menu** is one field, reachable from anywhere. It finds Items by their names and text, and runs **Commands** as the user types. It has one ranked list with no modes or prefixes.

**Opening it**
- **Mac, iPad with a keyboard and the web app:** ⌘K, or Ctrl-K outside macOS on the web.
- **Mac, iPad and wide-screen web:** a "Search or run… ⌘K" field at the top of the Contexts sidebar.
- **iPhone and iPad:** pulling down on a Context's first screen while it is scrolled to the top.
- **Web at phone widths:** a search button in the top bar.

**What it does**
- **Commands:** creating a Task, Note or Drawing, Saving a Bookmark, Importing a Book, opening a Filter, picking a Theme or Appearance, going to a Context, and opening Settings.
- **Finding Items:** Tasks, Notes, Bookmarks, Drawings and Books, by name and, where it applies, by text.
- **Replaced Searches:** Notes Search, Bookmarks Search and Library Search are removed. Article Search and Book Search stay inside the Reader.

## User Stories

### Opening and closing

1. As a Mac user, I want ⌘K to open the Command Menu from anywhere in the app, including a Drawing, the Reader and an open Task sheet, so that I can act at once without navigating first.
2. As an iPad user with a keyboard, I want ⌘K to open the Command Menu, so that it works like on the Mac.
3. As a web user on macOS, I want ⌘K to open the Command Menu, so that the shortcut matches the native app.
4. As a web user on Windows or Linux, I want Ctrl-K to open the Command Menu, so that the shortcut follows my platform.
5. As a web user, I want ⌘K or Ctrl-K to open the Command Menu instead of the browser's own search shortcut, so that the shortcut always means the same thing in the app.
6. As a Mac, iPad or wide-screen web user, I want a "Search or run… ⌘K" field at the top of the Contexts sidebar, so that I can find the Command Menu without knowing the shortcut.
7. As a user, I want clicking or tapping that field to open the Command Menu, so that the field and the shortcut do the same thing.
8. As an iPhone user, I want to pull down on a Context's first screen while it is scrolled to the top to open the Command Menu, so that it is one thumb gesture away.
9. As an iPad user, I want the same pull-down gesture, so that touch works without a keyboard.
10. As an iPhone user, I want a haptic tick when the pull passes the point where letting go opens the Command Menu, so that I know it will open.
11. As an iPhone user, I want pulling down on a list that is not at the top to scroll it as usual, so that the gesture never gets in the way of scrolling.
12. As an iPhone user, I want the pull to do nothing inside a Note, a Task sheet, a Drawing or the Reader, so that pulling there behaves as it does today.
13. As a web user at phone widths, I want a search button in the top bar, so that I can open the Command Menu where the browser's own pull-to-refresh takes the gesture.
14. As a user, I want the field focused, with the keyboard up on touch devices, as soon as the Command Menu opens, so that I can type at once.
15. As a user, I want Escape to close the Command Menu, so that I can back out without a pointer.
16. As a desktop user, I want clicking outside the Command Menu to close it, so that it never traps me.
17. As a user, I want ⌘K or Ctrl-K pressed while the Command Menu is open to close it, so that the shortcut toggles.
18. As a user, I want the Command Menu to open empty each time, so that old text never gets in my way.

### Look

19. As a Mac, iPad or wide-screen web user, I want the Command Menu as a floating panel about 600 pt wide near the top of the window, over a lightly dimmed window, so that it feels like Spotlight and keeps my place visible.
20. As an iPhone or phone-width web user, I want the Command Menu to slide down as a full-screen layer, with the results above the keyboard, so that it uses the small screen well. On iPhone the field floats at the bottom in a glass capsule with a round Close button, where the system puts its search bar; on the web it stays at the top.
21. As a user, I want the Command Menu drawn in the current Theme, in light and Dark mode, so that it looks like the rest of the app.
22. As a user, I want each result row to show its Context's symbol and its Title, so that I can tell a Note from a Task at a glance.
23. As a user, I want a row that matched in its text to show a one-line snippet with the match highlighted, so that I see why it was found.
24. As a user, I want a Task row to show its Priority and its Tags in their Tag Colors, so that it looks as it does in a Filter.
25. As a user, I want Tags on Note and Bookmark rows shown in their Tag Colors, so that rows look the same in every Context.
26. As a user, I want Command rows to show a symbol and their name, so that they stand apart from Items.
27. As a VoiceOver user, I want each row read with its kind and Title ("Note, Budget 2025"), and the snippet, so that I know what I'm picking.
28. As a VoiceOver user, I want the number of results announced as they change, so that I know whether anything was found.

### One list, no modes

29. As a user, I want Commands and Items in one list as I type, with no prefix to switch between them, so that I never have to think about modes.
30. As a user, I want up to three Commands whose name matches first, so that typing `new` puts "New Task" and "New Note" within reach.
31. As a user, I want Items whose name or Title matches next, then Items matching only in their text, so that the likeliest Item is on top.
32. As a user, I want Items of the Context I opened the Command Menu from first among equals, so that searching from Notes favours Notes.
33. As a user, I want the most recently changed Items first among the rest, so that what I'm working on is near the top.
34. As a user, I want an empty field to show the current Context's creation Command and my most recently opened Items, so that the Command Menu is useful before I type.
35. As a user, I want the recently opened Items kept per Device, so that each Device shows what I used there.
36. As a user, I want matching to ignore case and accents, so that `cafe` finds "Café" as the old Searches did.
37. As a user, I want a query to match anywhere in a word, so that `port` finds "Report" as the old Searches did.
38. As a user, I want results to appear while I type, without the field lagging, so that typing always feels instant.
39. As a user, I want name matches shown at once and text matches added as soon as they are found, so that a slow scan never hides the obvious result.
40. As a user, I want results from an older query never shown for a newer one, so that the list always matches what I typed.

### What is found

41. As a user, I want Tasks found by their Title and Description, so that I can find a Task by what I wrote about it.
42. As a user, I want Notes found by their Title and Body, so that I lose nothing Notes Search found.
43. As a user, I want Bookmarks found by their Title, Site, Address and Article, so that I lose nothing Bookmarks Search found.
44. As a user, I want Drawings found by their name, so that I can open any Drawing from anywhere.
45. As a user, I want Books found by their Title, file name and Author, so that I lose nothing Library Search found.
46. As a user, I want Filters found by their Title, so that I can open any Filter from anywhere.
47. As a user, I want Themes found by their name, Custom Themes included, so that I can switch looks from anywhere.
48. As a user, I want `@tag` in the query to narrow the results to Items carrying that Tag, so that `@work budget` finds work Items about budgets.
49. As a user, I want several `@tag`s to narrow by all of them, so that I can be precise.
50. As a user, I want the same Tag suggestions as in Quick Add while typing an `@` word, so that I pick existing Tags instead of guessing.
51. As a user, I want a query of only `@tag`s to list every Item carrying them, so that a Tag works as a quick cross-Context view.
52. As a user, I want Closed Tasks never found, since they no longer exist.

### Picking a result

53. As a user, I want the first row selected as I type, and Return to run the selected row, so that the common case is type and Return.
54. As a keyboard user, I want the arrow keys to move the selection, so that I never need the pointer.
55. As a user, I want clicking or tapping a row to run it, so that the pointer and touch work too.
56. As a user, I want opening an Item to close the Command Menu and leave where I was, the same as following a `penta://` link, so that going anywhere is one step.
57. As a user, I want a Note found by its Body opened scrolled to the first match, with the match highlighted, so that I land on what I was looking for.
58. As a user, I want a Task opened in its sheet, in its Context, so that I can work on it right away.
59. As a user, I want a Bookmark, Drawing or Book opened as it opens from its own list, so that nothing behaves differently.
60. As a user, I want a Filter Command to switch to Tasks and show that Filter, so that I can reach any list in one step.
61. As a user, I want "Go to Tasks", "Go to Notes" and the other Contexts as Commands, so that I can switch Context by typing.
62. As a user, I want a "Settings" Command, so that I can reach Settings by typing.

### New Task

63. As a user, I want "New Task" to add a Task with what I typed as Quick Add, so that `Buy milk p1 @home` is captured with its Priority and Tag in one go.
64. As a user, I want Quick Add's Shortcuts highlighted in the Command Menu's field as in the New Task sheet, so that I see what the Task will get.
65. As a user, I want tapping a highlighted Shortcut to Ignore it, as in the New Task sheet, so that Quick Add works the same everywhere.
66. As a user, I want ⌘Return to add the typed text as a Task whatever is selected, so that capturing never needs the arrow keys.
67. As a user, I want "New Task '<text>'" as the first row when nothing else matches, so that Return captures text that finds nothing.
68. As a user, I want adding a Task to close the Command Menu and leave me where I was, without switching Context, so that capture doesn't break my flow.
69. As a user, I want a short confirmation that the Task was added, so that I trust it went in.
70. As a user, I want "New Task" with an empty field to open the New Task sheet in Tasks, so that the Command still does something useful.

### Other creation Commands

71. As a user, I want "New Note" to create a Note and open it in Notes, with what I typed as its Title, so that I can start writing at once.
72. As a user, I want "New Drawing" to create a Drawing and open it, with what I typed as its name, so that I can start sketching at once.
73. As a user, I want "Save Bookmark" to Save the Address I typed or pasted into the field, so that saving a page needs no other dialog.
74. As a user, I want "Save Bookmark" offered with the clipboard's Address when the clipboard holds one, so that saving a copied link is one Return.
75. As a user, I want Saving an Address that is already a Bookmark to open that Bookmark, as Save does today.
76. As a user, I want "Import Book" to open the system's file picker and then show the Books Gallery, so that I see the imported Book.
77. As a web user, I want no Book Commands or Book results, since the web app has no Books.

### Theme and Appearance

78. As a user, I want each Theme and the Appearances System, Light and Dark as Commands, so that I can change the look by typing.
79. As a keyboard user, I want moving the selection onto a Theme or Appearance to preview it live, so that I see it before I choose.
80. As a keyboard user, I want Return to keep the previewed Theme or Appearance, so that choosing is one key.
81. As a keyboard user, I want Escape, or moving away from the row, to bring back the previous Theme or Appearance, so that previewing never changes anything by accident.
82. As a touch user, I want the first tap on a Theme or Appearance row to preview it and a second tap on the same row to keep it, so that I can try a look before choosing it.
83. As a touch user, I want closing the Command Menu without the second tap to bring back the previous look, so that a preview alone never sticks.
84. As a user, I want the kept Theme and Appearance to be the same settings that Settings shows, kept per Device as today, so that there is one source of truth.
85. As a user, I want the current Theme and Appearance marked in their rows, so that I know what is in effect.

### Replacing the Context Searches

86. As a Notes user, I want the search field gone from the Notes list, so that there is one way to find things.
87. As a Bookmarks user, I want the search field gone from the Bookmarks list, for the same reason.
88. As a Books user, I want the Library Search field gone from the Gallery, for the same reason.
89. As a reader, I want Article Search and Book Search to stay inside the open Article or Book, so that finding text in what I'm reading works as today.
90. As a Mac user, I want ⌘F in the Notes, Bookmarks and Books lists to open the Command Menu, so that my old habit still finds things.

### Everywhere

91. As a user, I want the Command Menu on the Mac, iPad, iPhone and web, so that it works everywhere.
92. As a user, I want the same ranking and matching on every Device, so that the same query finds the same Items everywhere.

## Implementation Decisions

- **One deep module: the Command Menu, in a new crate `penta-command-menu`**, over the Contexts' crates (ADR-0017). It holds every rule: matching, `@tag` narrowing, ranking, the Command list and what each row means. The clients draw the field and the rows, forward the query, run the picked row, and keep the per-Device recently opened list. It does no UI.
- **Its interface, roughly:**
  - **Open the Command Menu** with the Contexts' stores (Tasks, Notes, Bookmarks, and Books where present), plus the inputs that live in the clients:
    - Drawing names with their ids
    - the Theme names and the current Theme and Appearance
    - the current Context
    - the recently opened Items
    - whether an Address is on the clipboard
    - which Contexts this client has (the web has no Books)
  - **Query** returns the rows in order. Name matches come back at once. A second call, which can be cancelled, returns the text matches merged in.
  - **A row is either a Command or an Item.**
    - A Command row is a kind: New Task, New Note, New Drawing, Save Bookmark, Import Book, Filter (with its id), Theme (with its name), Appearance, Go to Context, or Settings. Some kinds carry an argument: the Quick Add result, a Title, or an Address.
    - An Item row is a Context, an Item ID, a Title, a snippet (with the match in UTF-16 units), and the Priority and Tags to show.
  - **Quick Add** is the existing Quick Add value from `penta-tasks`. The field keeps one while typing, and New Task uses its Title, Priority and Tags.
- **Ranking:**
  1. Up to three Commands whose name matches.
  2. Items whose name or Title matches.
  3. Items matching only in their text.

  Within each group, Items of the current Context come first, then the most recently changed. An empty query returns the current Context's creation Command, then the recently opened Items.
- **No row repeats.** When nothing matches, "New Task '<text>'" is the first row. When the query is a valid Address, "Save Bookmark" comes first.
- **Matching reuses `penta-search`'s Needle** (case and accents ignored, anywhere in a word) for every field. `@tag` words are taken out of the query and narrow the results by Tag, using Quick Add's Tag rules. Tag suggestions reuse the existing suggestion lookup.
- **Text search scans the files on each query; there is no index.** Each store gets, or reuses, a search over its texts:
  - Tasks gains one: Title and Description.
  - Notes keeps its existing Search: Title and Body.
  - Bookmarks keeps its existing Search: Title, Site, Address and Article.
  - Books' Listing matching covers Title, file name and Author.
  - Drawings and Book Text are not searched.
- **Speed:** the search never runs on the UI thread.
  - **Apple:** a background task, cancelled by the next keystroke.
  - **Web:** the wasm core runs on the main thread today. The text scan runs in short slices that yield to input, cancelled by the next keystroke, so typing never waits. Moving the core into a Worker is out of scope.
- **Benchmark:** 2,000 Tasks, 2,000 Notes and 500 Bookmarks with Articles must return every match within 100 ms on the M1. It's an ignored `benchmarks::` test run by `make bench`. Missing the bar means filing a `.scratch/` issue to evaluate a database for storage.
- **Recently opened Items** are a short per-Device list of Context and Item ID, kept by the client where it keeps the chosen Theme, and passed in.
- **Opening an Item** uses the existing `penta://` link routing on Apple and path routes on the web (ADR-0018), plus a "highlight first match of query" hint that the Notes editor honours.
- **Themes and Appearance** are applied through the existing Theme and Appearance settings. Preview sets them temporarily and puts the previous values back on revert, and only keeping them persists anything.
- **Bindings:** the Command Menu is exposed through UniFFI and the hand-written wasm bindings (ADR-0014), beside the existing surfaces.
- **Apple:**
  - **Opening it:** a "Command Menu" item in the Go menu with ⌘K, the sidebar field on Mac and iPad, and the pull gesture on a Context's first screen on iPhone and iPad. The pull is a custom gesture at the scroll top with a haptic, not `.refreshable`.
  - **Look:** a floating panel on Mac and iPad and a full-screen layer on iPhone, its field floating at the bottom. Not `.searchable`: the field must keep Quick Add's highlighted Shortcuts.
  - **Field:** the Quick Add field, reused.
  - **Removed:** the Notes, Bookmarks and Books list search fields, with ⌘F in those lists opening the Command Menu.
- **Web:**
  - **Opening it:** a document-level ⌘K/Ctrl-K handler (calling `preventDefault`), the sidebar field when wide, and the top-bar button at phone widths.
  - **Look:** a modal panel or a full-screen layer, with `role="combobox"`/`listbox` and `aria-activedescendant` for the selection.
  - **Field:** the Quick Add field, reused.
  - **Removed:** the Notes and Bookmarks list search fields.

## Testing Decisions

- **Test the Command Menu through its interface only**, in `penta-command-menu`, on temporary folders with real stores. Each test sets up Items, runs a query and checks the rows in order. Cover:
  - the ranking groups and the three-Command cap
  - the current Context and most-recently-changed tie-breaks
  - the empty query
  - every searched field, and the fields that are not searched (Drawing text, Book Text)
  - case and accent folding, and matching anywhere in a word
  - `@tag` narrowing, alone and combined
  - "New Task '<text>'" when nothing matches, and Save Bookmark first for an Address
  - the clipboard Address
  - the web having no Book rows or Commands
  - Filter, Theme and Appearance rows, with the current one marked
  - snippets with UTF-16 ranges and non-ASCII text
- **Tasks' new text search** is tested in `penta-tasks`, beside the store tests. Prior art: Notes' and Bookmarks' search tests.
- **The benchmark** follows the existing `benchmarks::` ignored tests run by `make bench`.
- **Rust tests live in the source files** (repo convention).
- **Apple and web:** thin model tests only (prior art: `TasksModelTests`, `NotesModel.test.ts`, `BookmarksModel.test.ts`). They check that the client:
  - passes the right inputs
  - runs each Command kind correctly
  - cancels a stale query
  - previews and reverts a Theme
  - records recently opened Items
- **UI tests:**
  - ⌘K opens and Escape closes
  - typing and Return opens a Note
  - ⌘Return adds a Task without switching Context
  - the pull gesture on iPhone opens the menu only at the top of the list

  Check the panel and the layer by eye with `make screenshot` in light and Dark mode.
- **Good tests check what the user sees** (rows and their order, and what a Command does), never how matching is computed.

## Out of Scope

- Searching Drawings' text and Book Text across the Library
- A search index or a database for storage; revisit only if the benchmark fails
- Commands for things inside an Item (Export Drawing, Close Task, Add Article and the like)
- Prefixes or modes in the field
- A Command Menu outside the app (global hotkey, Share Sheet, widgets)
- Moving the web core into a Worker
- Fuzzy or typo-tolerant matching
- Books on the web

## Further Notes

- **Terms:** the Command Menu and Command are in the App glossary. Notes Search, Bookmarks Search and Library Search have been removed from the Context glossaries.
- **Earlier spec:** Quick Add's spec put a global Quick Add entry point out of scope. The Command Menu's New Task is that entry point.
