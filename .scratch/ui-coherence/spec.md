# UI coherence: Context tabs, one look for every Context, professional Task sheets

Status: ready-for-agent
**ADRs:** ADR-0023, ADR-0025

## Problem Statement

On iPhone, the Contexts live on a separate sidebar page. Its button looks like a Back chevron, so a Context's first screen looks like a pushed screen, and `<` sometimes goes back one screen and sometimes goes to the Context list. Reaching another Context takes several taps: from an open Note to Tasks is back, back, Tasks. Settings sits on a grey strip pinned to the bottom of that page, which looks like nothing else in iOS.

The five Contexts don't look like parts of one app:
- Only Bookmarks has a title. Tasks, Notes, Drawings and Books have none.
- The toolbars hold different things in a different order.
- Notes and Bookmarks use inset grouped lists, while Tasks, Filters and Tags use plain ones. In the inset grouped lists, a row swiped to Delete animates with sharp corners and then jumps to round ones.
- Tags show up as coloured plain words in Task rows, as pills in the Task sheet and in Bookmark rows, and not at all in Note rows. Two Tags in a Task row (`home shopping`) read as one, and a Tag with Default Tag Color is too faint to read.
- The Drawings and Books Galleries caption their cells differently.
- Edit swipe actions are blue, the Tags swipe is indigo, and the rest of the app uses the lavender accent.

In Tasks:
- The bar of Favorites is made of flat grey chips that don't match the glass controls around them. It scrolls sideways, and "Filters" sits among the Favorites although it opens something else.
- Nothing at the top says which Filter is shown.
- The Task sheet repeats the Title as its navigation title and packs Title, Description, a grey "P1–P4" segmented control and the Tags into one unlabelled card. It has no button to close it and no way to mark the Task Done.
- The New Task sheet has text-only Cancel and Add buttons. Its Tag suggestions grow inside the card and push the Description away. Priority and Tags can only be set by typing Shortcuts.
- The floating "+" shows through a sheet at medium height as a purple glow.

Smaller issues:
- A Bookmark without an Article leaves the app for Safari.
- Some Settings screens have repeated or misaligned labels.

## Solution

**Context tabs.** On iPhone, the Contexts become tabs in a tab bar that shrinks while scrolling. Switching Context takes one tap, and each Context keeps where the user was in it. On iPad, the same tabs can be shown as a sidebar, which the user can collapse back into tabs. The Mac keeps its sidebar.

**Settings** opens as a sheet from a gear button. The gear is the last item in the toolbar of every Context's first screen (iPhone and iPad). The Mac keeps ⌘,.

**One look for every Context:**
- Every Context's first screen has a large title, in one row with the toolbar (`.inlineLarge`).
- The trailing toolbar has the same order everywhere: the Context's own controls (Tag filter, Sort), then Search, then Settings last. A slot is left out when a Context doesn't have it.
- Every list in a Context is plain.
- Tags are shown the same way everywhere, as pills in their Tag Color.
- Drawings and Books use one Gallery cell layout.
- Every action that isn't Delete or Favorite uses the app's accent.

**Tasks:**
- The Tasks title is the shown Filter's Title. A menu on the title lists the Favorites and "Filters". This replaces the bar of chips on iPhone and iPad.
- The Task sheet gets a header with the Priority-coloured circle (tap: Done) and a large Title field, the Description below it, and a row of glass buttons for Priority and Tags. Then come the sections Parent, Subtasks and Blocked by. Its toolbar has a close button and a menu with Reject.
- The New Task sheet uses the system's close and confirm buttons. A toolbar above the keyboard holds Priority, Tags and, while an `@` word is typed, the matching Tag suggestions.

**The "+"** stays a floating button within thumb reach. It is drawn in Liquid Glass, sits above the tab bar, and is hidden while a sheet covers its Context.

**Polish.**
- A Bookmark without an Article opens in an in-app browser.
- The Settings labels are cleaned up.

## User Stories

### Context tabs (iPhone)

1. As an iPhone user, I want the five Contexts as tabs at the bottom, so that switching Context takes one tap.
2. As an iPhone user, I want the tabs in the fixed order (Tasks, Notes, Drawings, Bookmarks, Books) with their symbols, so that I find each where I expect it.
3. As an iPhone user, I want the tab bar to shrink while I scroll down and come back when I scroll up, so that the screen belongs to the Context while I read.
4. As an iPhone user, I want a Context's first screen to have no Back chevron, so that `<` always means "back one screen".
5. As an iPhone user, I want each tab to remember what is pushed in it (a Filter, a Note, an Article), so that switching away and back returns me where I was.
6. As an iPhone user, I want tapping the selected tab again to go back to its first screen, as in every iOS app, so that I can reset a Context quickly.
7. As an iPhone user, I want the left-edge swipe to go back within the Context, so that it works like in any iOS app.
8. As an iPhone user, I want the app to open on the Context I used last, so that I continue where I left off.

### Context tabs (iPad and Mac)

9. As an iPad user, I want the Contexts as tabs that I can turn into a sidebar and back, so that I choose between room and overview.
10. As an iPad user, I want the Notes list beside the open Note as today, so that the wide layout is kept.
11. As a Mac user, I want the Contexts sidebar as today, so that nothing I'm used to changes.
12. As a Mac user, I want ⌘1–⌘5 to keep switching Contexts, so that my shortcuts keep working.

### Context tabs (all Devices)

13. As a user opening a Drawing or a Book, I want it to fill the whole window with no tabs or sidebar, as today, so that I can work without distraction.
14. As a user, I want going back from a Drawing or a Book to return to its Context, so that I continue where I was.
15. As a user, I want `penta://` Links to select their Context's tab and open the Item, so that Links work as before.
16. As a user, I want the last Context remembered per Device, so that each Device opens where I left it.

### Settings

17. As an iPhone or iPad user, I want a Settings gear as the last item in the toolbar of every Context's first screen, so that Settings is always in the same place.
18. As an iPhone or iPad user, I want Settings to open as a sheet with a close button, so that closing it returns me to exactly where I was.
19. As an iPhone or iPad user, I want Tags, Cloud Backing and Books settings to push inside the Settings sheet, so that I can go back and forth without leaving Settings.
20. As a user, I want "Cloud Backing needs attention" in Drawings to open Settings, as today, so that I can fix Sync from where I noticed the problem.
21. As a Mac user, I want Settings only on ⌘, and in the app menu, with no gear in the toolbar, so that the app follows Mac convention.
22. As an iPhone user, I want no grey strip at the bottom of any screen for Settings, so that every screen looks native.

### One look for every Context

23. As a user, I want every Context's first screen to have a large title in one row with the toolbar, so that I always know where I am and the content starts high.
24. As a user, I want pushed screens and sheets to have inline titles, so that the hierarchy is visible from the title alone.
25. As a user, I want the trailing toolbar ordered as the Context's own controls, then Search, then Settings last, so that every control is where I expect it in every Context.
26. As a user, I want a Context without some control to simply leave out its slot, so that no control is a placeholder.
27. As a user, I want the Notes and Bookmarks lists plain, like Tasks and Filters, so that every list looks alike.
28. As a user swiping a row to Delete, I want the row to keep its shape through the whole animation, so that the swipe looks smooth.
29. As a user, I want Tags shown as pills in their Tag Color in Task rows, Bookmark rows, the Task sheet and the Note editor, so that a Tag looks the same everywhere.
30. As a user, I want two Tags to read as two separate Tags, so that I never mistake `home shopping` for one Tag.
31. As a user, I want a Tag with Default Tag Color readable in a row, so that I can see my Tags without straining.
32. As a user, I want Drawings and Books cells captioned alike (the name left-aligned, then one secondary line), so that the Galleries look like parts of one app.
33. As a reader, I want a Book cell's secondary line to show its Reading Progress, so that I see how far I am without a badge on the Cover.
34. As a user, I want Edit and Tags swipe actions in the app's accent, so that colour means the same thing everywhere.
35. As a user, I want Delete in red and Favorite in yellow, as today, so that those colours keep their meaning.

### The "+"

36. As a user, I want the "+" at the bottom right of every Context that creates Items, within thumb reach, so that adding is one tap away.
37. As a user, I want the "+" drawn in Liquid Glass with the accent tint, so that it matches the tab bar and toolbar buttons.
38. As an iPhone user, I want the "+" above the tab bar, never covering it, so that both stay usable.
39. As a user, I want to scroll a list far enough that its last row clears the "+", as today, so that no row is hidden.
40. As a user, I want the "+" hidden while a sheet covers its Context, so that it doesn't glow through the sheet.
41. As a user, I want the "n" key to keep triggering the "+" with a keyboard, so that keyboard creation keeps working.

### Tasks: switching Filters

42. As an iPhone or iPad user, I want the Tasks title to be the shown Filter's Title, so that I always know which list I'm looking at.
43. As an iPhone or iPad user, I want a tap on the title to open a menu of my Favorites, so that switching between them takes two taps from anywhere in the list.
44. As an iPhone or iPad user, I want the shown Favorite checked in that menu, so that the menu also tells me where I am.
45. As an iPhone or iPad user, I want "Filters" at the end of the menu, below a divider, so that all Filters are reachable but not mixed with the Favorites.
46. As an iPhone or iPad user, I want the Filters list titled "Filters", so that it is recognisable as a list of lists.
47. As a user, I want a Filter opened from the Filters list pushed with its Title, as today, so that Back returns to the list.
48. As an iPhone or iPad user, I want no bar of chips at the bottom of Tasks, so that the bottom holds only the tab bar and the "+".
49. As a user, I want the Favorites in the same order as in the Filters list, so that reordering Filters also orders the menu.
50. As a Mac user, I want the Favorites switch in the toolbar as today, so that the Mac keeps its layout.
51. As a user, I want the Sort menu kept in the toolbar, before Settings, so that sorting works as today.
52. As a user, I want the Revert toast above the "+" row and the tab bar, so that it never hides either.

### Tasks: the Task sheet

53. As a user, I want the Task's circle, in its Priority colour, beside the Title at the top of the sheet, so that I recognise the Task as in the list.
54. As a user, I want tapping that circle to mark the Task Done, with the toast to Revert, as in the list, so that I can finish a Task from its sheet.
55. As a user, I want the Title as a large field without a box, and no repeated title above it, so that the sheet looks like the Task itself, not a form about it.
56. As a user, I want the Description directly below the Title, so that what I read in the list continues there.
57. As a user, I want a Priority button showing the Priority's coloured circle and "P1"–"P4", so that Priority looks the same as in the list.
58. As a user, I want tapping the Priority button to open a menu of the four Priorities with their coloured circles, so that I change Priority in two taps.
59. As a user, I want a Tags button showing the Task's Tags as pills, or "Add Tags", so that I see and change them in one place.
60. As a user, I want the Priority and Tags buttons in one row of glass buttons below the Description, so that the sheet's top stays compact.
61. As a user, I want the Parent, Subtasks and Blocked by sections below, as today, so that nothing I use goes away.
62. As a user, I want the Subtasks section to start in view at medium height for a Task with a short Description, so that I see a Task's parts without dragging the sheet up.
63. As a user, I want the last row of Blocked by to read "Add Blocker", so that the action reads naturally.
64. As a user, I want a Blocked by section with no Blockers to show only that row, so that the section never looks broken.
65. As an iPhone or iPad user, I want a close button in the sheet's toolbar, so that I can close it without swiping.
66. As a user, I want the close button disabled while the Title is empty, as swiping is today, so that a Task never loses its Title.
67. As a user, I want a "…" menu in the sheet's toolbar with Reject, so that every Close of a Task is reachable from its sheet.
68. As a user, I want a Subtask or Blocker opened from the sheet to show the same layout, pushed with Back, as today, so that every Task's sheet looks alike.
69. As a user, I want the sheet to keep saving as I go, as today, so that nothing changes about when my edits are kept.
70. As a user, I want the Revert toast in the sheet drawn like the rest of the app's glass, so that it fits in.
71. As a Mac user, I want the sheet's Done button kept, so that the Mac keeps its convention.

### Tasks: the New Task sheet

72. As an iPhone or iPad user, I want the system's close and confirm buttons in the New Task sheet, so that it looks like every other iOS sheet.
73. As a user, I want the confirm button disabled while the Title is empty, as today, so that I can't add a Task without a Title.
74. As an iPhone or iPad user, I want a toolbar above the keyboard with a Priority button and a Tags button, so that I set them without knowing the Shortcuts.
75. As a user, I want a Priority picked from that toolbar to win over a Priority Shortcut typed before it, and a later Shortcut to win over it, so that the last action wins, as in the Task sheet.
76. As a user, I want Tags picked from that toolbar added alongside the Tag Shortcuts, so that both ways combine.
77. As a user, I want the picked Priority and Tags visible in the keyboard toolbar's buttons, so that I see what the Task gets before adding it.
78. As an iPhone or iPad user typing an `@` word, I want the matching Tags as chips in the keyboard toolbar instead of a list in the sheet, so that the Description stays in place.
79. As a user, I want the chips in Relevance order with "Create Tag" last, as the list is today, so that the best match is nearest.
80. As a user, I want picking a chip to complete the `@` word, as picking from the list does today, so that Shortcuts work as before.
81. As a keyboard user on iPad, I want the arrow keys and Return to pick a suggestion, and Escape to close the suggestions, as today, so that nothing changes when I type with a keyboard.
82. As a user, I want the sheet to stay open after Add, cleared and focused, as today, so that I can add several Tasks in a row.
83. As a user, I want New Subtask's field to offer the same suggestions, so that Subtasks are added like Tasks.
84. As a Mac user, I want the suggestion list below the Title as today, so that the Mac, which has no keyboard toolbar, keeps working.

### Polish

85. As a user opening a Bookmark without an Article, I want its page in an in-app browser, so that I stay in the app.
86. As a user, I want the first Settings group without the vague "Common" header, so that the Settings read cleanly.
87. As a reader, I want Books settings not to repeat "Page Style" as header and row, so that the screen reads cleanly.
88. As a reader, I want Reset Page Colors as a proper row, so that it looks tappable when it is.
89. As a reader, I want the Highlight Colors' "+" on the line of the colours while they fit, so that the swatches don't look broken.
90. As a user, I want every row label in Cloud Backing lined up, so that the screen looks tidy.
91. As a user, I want the Relevance in Settings › Tags labelled, so that I know what the number means.

## Implementation Decisions

**Shell**
- The app's single window becomes a `TabView` with one `Tab` per Context in `AppContext` order, styled `.sidebarAdaptable`. It shows a tab bar on iPhone, tabs or a sidebar on iPad, and a sidebar on the Mac.
- The tab bar minimises on scroll down on iPhone.
- `NavigationSplitView`, the compact-column binding and the pinned Settings strip are removed.
- An open Drawing or Book still replaces the whole shell, as today.
- Each tab owns its `NavigationStack`, bound to that Context's existing path in its model (the Tasks open-Filter path, the Notes and Bookmarks pushed paths). This replaces the single shared stack whose path switched with the Context.
- Tapping the selected tab again empties that tab's path (system behaviour).

**AppNavigation**
- `selected` drives the tab selection and is still remembered per Device.
- `Destination` and its `.settings` case go away.
- `isShowingSettings` becomes the presentation flag of the Settings sheet on iPhone and iPad. It no longer replaces the detail.
- `follow(_:)`, `canSwitchContext` and the `-UITesting…` launch arguments keep their meaning. `-UITestingOpenSettings` presents the sheet.
- On the Mac, ⌘1–⌘5 select the tab.

**Settings**
- The Settings view gets its own `NavigationStack` and a close button inside the sheet.
- A shared toolbar item (Settings gear, `.topBarTrailing`, last) is added to every Context's first screen on iPhone and iPad. Pushed screens don't get it.
- The Drawings sync warning sets the same flag as today.

**Toolbar order**
- On iPhone and iPad, the trailing toolbar of a Context's first screen is: the Context's own controls (Tag filter menu, Sort menu), then the search item, then the Settings gear.
- Search keeps its top-trailing, minimised placement.
- Adding Search to Tasks or Drawings is out of scope (see below).

**Titles**
- Every Context's first screen sets `navigationTitle` with the large display mode.
- Tasks uses the shown Filter's Title, or "Filters" for the Filters list. The inline title of Tasks is removed.

**Lists**
- Notes and Bookmarks lists use `.plain`.
- Tasks keeps its custom rows; Filters and Settings › Tags are already plain.
- Settings forms stay grouped.

**Tags**
- `TagPill` (moved next to the other shared views, out of the Tasks Context) is the one Tag rendering. It is used in Task rows, Bookmark rows, the Task sheet's Tags button and the Note editor's Tag line.
- A Task row's Tags are a non-wrapping row of pills that is cut off at the end, keeping the one-line limit.
- Default Tag Color uses `.secondary`, not `.tertiary`.

**Gallery cell**
- One caption layout for Drawings and Books: the name in `.subheadline`, left-aligned, two lines at most, then one `.caption` `.secondary` line.
- That line is the modified date for Drawings and the Reading Progress for Books. The Books percentage badge goes; the progress bar on the Cover stays.

**Accent**
- Edit and Tags swipe actions and their context menu counterparts use the app accent.
- Delete stays destructive red and Favorite stays yellow.

**"+" (the add-button modifier)**
- On iOS it is drawn with the system's prominent glass style tinted with the accent, at a size that lines up with the tab bar.
- It stays bottom-trailing within the safe area, which with a tab bar puts it above the bar.
- Views that present a sheet hide it while the sheet is shown, through one flag that the modifier takes. Each presenter does not hide it on its own.
- Lists keep their scroll-past room equal to the "+" row.

**Tasks switching**
- On iOS, the Tasks first screen's title gets a `toolbarTitleMenu`. It holds a `Picker` over the Favorites of the existing bar entries in their order, then a divider, then "Filters", which selects the Filters list entry.
- Selecting sets the model's shown list as the chips do today. No Tasks model change is needed.
- The bar of chips stays as the Mac's toolbar segmented control only.
- The bottom inset that kept room for the bar is replaced by the scroll-past room for the "+".

**Task sheet**
- The edit form is restructured:
  - A header row holds the Task's circle (the existing row circle and its Done toggle through the model, with the sheet's existing toast) and the Quick Add Title field in a large font, without a Form row background. The Description editor sits under it in the same section.
  - Then comes a row of glass-styled buttons: a Priority `Menu` whose label is the coloured circle and "P n", and the Tags button with pills, opening the existing Tag picker. They replace the segmented Picker and the old Tags row.
  - Then come the Parent, Subtasks and Blocked by sections as today, with "Add Blocker" replacing "Add Blocked by".
- The navigation title is the Task's Title as last saved, kept only for the pushed forms' Back label. It is hidden in the bar where it would repeat the field.
- The toolbar holds a close button (`role: .close`), disabled while the Title is empty, and a "…" `Menu` with Reject (destructive).
- Picking a Priority from the menu Ignores a pending Priority Shortcut, as the segmented Picker does today.
- On the Mac, the existing Done button stays.

**New Task sheet**
- Cancel and Add become `Button(role: .cancel)` and `Button(role: .confirm)`.
- On iOS, a `ToolbarItemGroup(placement: .keyboard)` holds the Priority menu, the Tags button and, while the Quick Add field has an open `@` query, the suggestion chips.
- The chips are the same suggestions the field computes today (matches, then "Create Tag"). Picking one goes through the same pick path.
- The field exposes its suggestions and pick action so that the keyboard toolbar can show them. The Quick Add rules stay in the core's `TaskQuickAdd`.
- Priority picked in the toolbar is applied like the Task sheet's picker: it Ignores a pending Priority Shortcut, and a later Shortcut wins. Tags picked in the toolbar are merged with the Shortcut Tags when the Task is added.
- The in-sheet suggestion list remains on the Mac.
- The New Subtask row uses the same keyboard toolbar.

**Polish**
- A Bookmark without an Article opens with `openURL(_:prefersInApp: true)`.
- Settings fixes:
  - Remove the "Common" header.
  - Drop the duplicate Page Style header.
  - Make Reset a regular button row.
  - Let the "+" in Highlight Colors flow with the swatches.
  - Reserve icon width in the Cloud Backing rows so that labels line up.
  - Label the Relevance column.

**Supersedes**
- This spec supersedes `navigation-overhaul` stories 1–7, 15–17, 22 (the grey strip), 26–30 (the Tasks bottom bar) and 58–67 for Apple only.
- The core and the stored data are unchanged.

## Testing Decisions

- A good test drives the app as the user does and checks what the user sees: which Context's content is on screen, which sheet is up, which Filter's Tasks are listed. It never checks view types or the structure of the view hierarchy.
- **Main seam: the existing UI tests**, driven by accessibility identifiers. Existing identifiers are kept where the control survives: `settings` becomes the gear, `tasks-lists` becomes the title menu, and `add-*`, `task-title`, `task-tags` and `task-add-blocker` stay. They cover:
  - one tap switches Context;
  - each tab keeps its pushed screen across a switch;
  - the Settings sheet opens from every Context's first screen and closes back to it;
  - the Tasks title menu switches Favorites and opens Filters;
  - the Task sheet's circle marks Done and the toast Reverts;
  - the close button is disabled with an empty Title;
  - Reject from the "…" menu;
  - the keyboard toolbar's Priority, Tags and suggestion chips set what the added Task gets.
  - Prior art: `TasksUITests`, `NotesUITests`, `BooksUITests`, `GalleryFlowUITests`.
- **Unit tests at `AppNavigation`** cover the Settings flag, the remembered Context, `follow(_:)` selecting the tab, and the `-UITesting…` launch selection. Prior art: `AppNavigationTests`.
- **The Priority-then-Shortcut "last action wins" rule** is tested where it already lives: the Quick Add tests in the core and `TasksModelTests`. It is not tested again in the UI.
- **Visual coherence is reviewed by eye** with `make screenshot DEVICE=mac|ipad|iphone` for Drawings, `SCREEN=tasks`, `SCREEN=task` and `SCREEN=settings`, in light and dark. It is not automated.
- Update every existing UI test that navigates through the sidebar, the pinned Settings row or the Tasks chips. A test that fails before the change is a finding to fix or file.

## Out of Scope

- The web app. It follows in its own spec, mirroring this one.
- Adding Search to Tasks or Drawings.
- A rounded block background for code blocks in Markdown (Notes, Task Descriptions).
- The Drawing editor's and the Reader's own chrome.
- Note row content (dates, Tags in Note rows).
- Any change to the core, the file formats, Sync or the Filters' Query language.

## Further Notes

- Five Contexts fill the iPhone tab bar exactly; a sixth tab would bring "More". That is why Settings is a toolbar gear, not a tab.
- The earlier move to a sidebar wanted to give the screen back to the Context. The minimising tab bar does that, without the extra taps.
- The floating "+" already leaves room: the Tasks bar is offset beside it, and a Filter's list scrolls past its last row. Story 39 keeps that. The only problem found with the "+" was the glow through sheets.
