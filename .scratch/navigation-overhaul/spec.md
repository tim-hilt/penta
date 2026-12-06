# Navigation overhaul: Contexts sidebar, grouped Settings, flat Tasks list

Status: ready-for-agent
**ADRs:** ADR-0018, ADR-0020, ADR-0021

## Problem Statement

On iPhone, the Context tab bar takes the bottom of every screen, though the user switches Context rarely. Each Context's toolbar carries a Settings gear. Settings is one flat list that mixes Appearance, the Books' options, Tags and Cloud Backing.

The Tasks list wastes space. Every row keeps an empty collapse-chevron slot on the left, so the circles sit far from the edge. The Active/Backlog switch fills the top, out of thumb reach. Subtasks are tied to their Parent's place, so the order can't say which Task gets done next. Dropping a Task onto another to make it a Subtask doesn't work on iPhone. Closed Subtasks stay in the list struck through and can't be used, which is confusing.

The web app has the same issues: a bottom Context tab bar at phone widths, and Settings as one modal dialog.

## Solution

**Contexts sidebar.** The Contexts move into a sidebar.
- **iPhone:** the app opens straight into the last Context. The sidebar button or the system's left-edge swipe shows the Context list.
- **iPad:** a sidebar column the user shows and hides.
- **Mac:** keeps its sidebar.
- **Web, wide screens:** the sidebar stays.
- **Web, phone widths:** a sidebar button opens the Context list full screen.

**Settings.** The Settings row sits at the bottom of the sidebar (not on the Mac, which keeps ⌘,). It opens Settings where the Context was shown. Settings is grouped:
- **Common:** Appearance inline, Tags, and Cloud Backing with its status.
- **Contexts:** one submenu per Context that has settings of its own; today only Books.

**Tasks.**
- Active and Backlog move to a bottom bar, and the list starts right under a slim top bar.
- Rows start at the normal margin, with no indentation and no collapsing.
- A Parent shows how many of its Subtasks are Done. A Subtask shows its Parent's Title.
- Each list has one manual order, in which any Task can sit anywhere, Subtasks included.
- Dragging only reorders. The Parent is picked in the Task's Edit sheet.
- Closed Tasks leave the list.

## User Stories

### Contexts sidebar (Apple)

1. As an iPhone user, I want no Context tab bar at the bottom, so that the screen belongs to the Context I'm in.
2. As an iPhone user, I want the app to open straight into the Context I used last, so that the Context list never stands in my way.
3. As an iPhone user, I want a sidebar button at the top left of every Context's first screen, so that I can reach the other Contexts.
4. As an iPhone user, I want to swipe right from the left edge to show the Context list, so that switching works like going back in any iOS app.
5. As an iPhone user, I want picking a Context in the list to show it right away, so that switching takes one tap.
6. As an iPad user, I want the Contexts in a sidebar column that I can show and hide, so that I choose between room and quick switching.
7. As an iPad user, I want no Context tab bar, so that iPad and iPhone work alike.
8. As a Mac user, I want the Contexts sidebar as today, so that nothing I'm used to changes.
9. As a user, I want the Contexts in the sidebar in the fixed order (Tasks, Notes, Drawings, Bookmarks, Books) with their symbols, so that I find them where I expect.
10. As a user opening a Drawing or a Book, I want it to fill the whole window as today, with no sidebar, so that I can work without distraction.
11. As a user, I want going back from a Drawing or a Book to return to its Context, so that I continue where I was.
12. As a user, I want `penta://` links to switch to their Context and open the Item, so that links work as before.
13. As a user, I want the last Context remembered per Device, so that each Device opens where I left it.
14. As a Mac user, I want ⌘1–⌘5 to keep switching Contexts, so that my shortcuts keep working.

### Settings (Apple)

15. As an iPhone or iPad user, I want no gear in the Contexts' toolbars, so that the toolbars hold only what the Context needs.
16. As an iPhone or iPad user, I want a Settings row pinned to the bottom of the sidebar, so that Settings is always in one place.
17. As an iPhone or iPad user, I want Settings to open where the Context was shown (on iPhone, pushed like any screen), so that it feels like the system's Settings app.
18. As a Mac user, I want Settings only on ⌘, and in the app menu, with no row in the sidebar, so that the app follows Mac convention.
19. As a user, I want the Settings root to show Appearance inline, so that the most-used setting needs no extra tap.
20. As a user, I want Tags as a common item in Settings, not under a Context, so that app-wide Tags are managed in one place.
21. As a user, I want Cloud Backing as its own item showing the Connected Cloud Provider and the Sync status, so that I see at a glance whether Sync works.
22. As a user, I want a Contexts group in Settings with one submenu per Context that has settings of its own, so that each Context's options are together.
23. As a reader, I want Page Style, Page Colors and Highlight Colors in the Books submenu, so that they no longer mix with the rest.
24. As a user, I want Contexts without settings of their own left out of Settings, so that I never open an empty submenu.
25. As a user, I want every setting to keep working as today, so that the regrouping changes nothing but where things are.

### Tasks screen (Apple)

26. As an iPhone or iPad user, I want Active and Backlog as tabs in a bottom bar, so that I switch lists within thumb reach.
27. As an iPhone or iPad user, I want only a slim bar with the sidebar button at the top, with no title, so that the list starts near the top of the screen.
28. As an iPhone or iPad user, I want the list to scroll under the top bar, so that no space is wasted.
29. As a user, I want the "+" to float above the bottom bar as today, so that adding a Task is one tap away.
30. As a user, I want the Revert toast to show above the bottom bar, so that it never hides the tabs.
31. As a Mac user, I want the Active/Backlog switch in the toolbar as today, so that the Mac keeps its layout.

### Tasks list

32. As a user, I want each row's circle at the list's normal leading margin, so that no space is wasted on the left, as in Todoist.
33. As a user, I want no collapse chevron, so that rows aren't cluttered.
34. As a user, I want Subtasks at full width, not indented, so that every row has the same room.
35. As a user, I want a Parent to show a Subtask symbol and how many of its Subtasks are Done out of all, e.g. "1/3", so that I see it has parts and how far they are.
36. As a user, I want a Subtask to show an arrow and its Parent's Title, faded and truncated, so that I see what it belongs to.
37. As a user, I want the Parent marker and the Subtask marker on the line with the Tags, so that rows stay compact.
38. As a user, I want a Task that is both a Parent and a Subtask to show both markers, so that nothing is hidden.
39. As a user, I want Closed Tasks, Subtasks included, to leave the list once the Close is committed, so that no row looks usable when it isn't.
40. As a user, I want a pending Done to stay in place, marked Done, until the toast goes, so that Revert still works as today.
41. As a user, I want the Blocked lock to stay at the end of the row, so that I still see what is Blocked.

### Order and Parent

42. As a user, I want one manual order per list in which I can drag any Task anywhere, so that the order says what I work on next.
43. As a user, I want to drag a Subtask above its Parent or among another Parent's Subtasks, so that order and structure are independent.
44. As a user, I want reordering a Task to keep its Parent, so that dragging never changes structure by accident.
45. As a user, I want dragging to only reorder, never make a Subtask, so that a drag always does what I expect.
46. As a user, I want a Parent picker in a Task's Edit sheet, so that I can make it a Subtask of any Open Task.
47. As a user, I want "None" in the Parent picker, so that a Subtask can become a Task of its own.
48. As a user, I want the Parent picker to refuse the Task itself and its own Subtasks, so that the structure stays a tree.
49. As a user, I want "Add Subtask" in the context menu as today, so that breaking a Task down stays quick.
50. As a user, I want a new Subtask to appear directly below its Parent, so that I see where it went.
51. As a user, I want a Task that becomes a Subtask of a Task in the other list to move to that list, directly below its new Parent, so that it follows its top-level Task's planning.
52. As a user, I want a Task whose Parent changes within the same list to keep its place, so that only the marker changes.
53. As a user, I want a top-level Task I move between Active and the Backlog to go to the end of the other list, followed by its Open Subtasks in their current order, so that it arrives in one piece.
54. As a user, I want a Task I create to go to the end of its list, as today, so that new Tasks don't push others down.
55. As a user, I want the order to Sync to my other Devices, so that every Device shows the same plan.
56. As a user with Tasks from before this change, I want their order derived once from how they are listed today, so that my lists look the same after updating.
57. As a user, I want that derivation to happen once and never redo itself, so that later reordering sticks.

### Web app

58. As a web app user on a wide screen, I want the Contexts sidebar as today, with Settings pinned to its bottom, so that it matches the native app.
59. As a web app user on a phone-sized screen, I want no bottom Context tab bar, so that the screen belongs to the Context.
60. As a web app user on a phone-sized screen, I want a sidebar button at the top left that opens the Context list full screen with Settings at its bottom, so that I can switch Contexts.
61. As a web app user on a phone-sized screen, I want picking a Context to close the list and show it, so that switching takes one tap.
62. As a web app user, I want no custom swipe gesture, so that the browser's own back swipe keeps working.
63. As a web app user, I want Settings as a page instead of a dialog, structured as in the native app, so that both look and work alike.
64. As a web app user, I want Settings, Tags and Cloud Backing at their own addresses (`/settings`, `/settings/tags`, `/settings/cloud-backing`), so that the browser's back and forward work and I can open them directly.
65. As a web app user, I want those addresses to work on a first visit and after a reload, so that links to Settings are reliable.
66. As a web app user on a phone-sized screen, I want Active and Backlog in a bottom bar, so that switching is within thumb reach.
67. As a web app user on a wide screen, I want the Active/Backlog switch at the top as today, so that it works like the Mac.
68. As a web app user, I want the same flat Tasks list, markers, Parent picker and reordering as in the native app, so that both clients agree.
69. As a web app user with a mouse, I want dragging a row to only reorder it, with no "drop under", so that it matches the native app.
70. As a web app user, I want resizing between wide and phone widths to switch layouts without a reload, as today, so that the layout always fits.

## Implementation Decisions

- **Apple shell:**
  - `NavigationSplitView` replaces the `TabView` on all Apple platforms, with one code path. On iPhone it collapses to a stack whose root is the Context list; launch shows the selected Context's column, so the list is reached by the back/sidebar button or the edge swipe.
  - The selection model stays `AppNavigation`: its selected Context, remembered per Device, plus a Settings destination on iPhone and iPad. The Settings sheet goes away there.
  - Opening a Drawing or a Book still replaces the whole window.
- **Gears:** the `SettingsButton` is removed from every Context's toolbar (Tasks, Drawings Gallery, Books, Coming soon).
- **Settings view:**
  - The root is a grouped `Form`. Common: Appearance as an inline picker, a Tags row pushing Manage Tags, and a Cloud Backing row pushing the Cloud Backing form, with the Cloud Provider and the Sync status as its value.
  - The Contexts group lists a row per Context that contributes settings. Today only Books, whose submenu holds Page Style, Page Colors and Highlight Colors.
  - The same view serves the Mac's Settings window.
- **Tasks screen (Apple):**
  - On iOS, Active and Backlog are the segmented picker, bound to the model's planning, placed in the bottom bar (`.bottomBar`), not a `TabView`, which iPadOS shows at the top. The top toolbar keeps only the sidebar button: no title, inline mode.
  - The Mac keeps the segmented picker in the toolbar.
  - The "+" and the Revert toast sit above the tab bar.
- **Task row (Apple and web):**
  - The disclosure chevron and the depth indentation go; collapsing state goes from both models.
  - The line with the Tags gains, before the Tags:
    - **for a Parent:** a Subtask symbol and "Done/total" over its direct Subtasks, counting Open and Done, not Rejected
    - **for a Subtask:** an arrow symbol and its direct Parent's Title, faded and truncated
- **Tasks store (`penta-tasks`), interface changes:**
  - **Listing** returns each list's Open Tasks as a flat sequence in manual order. Each row has its Blocked flag, its Parent's Item ID and Title (if any), and its Subtasks' Done and total counts. Closed Tasks, Subtasks included, are not listed, except a pending Done shown in place as today. Depth and the tree walk go.
  - **Move** becomes a position in the list only: before a given Task, or at the end. It never changes the Parent.
  - **Set Parent** is a separate operation: a Task or none.
    - It refuses the Task itself and its own Subtree, as the move does today.
    - In the same list, the position is kept.
    - If the new top-level Task is in the other list, the Task (with its Subtasks) moves there, placed directly below its new Parent.
  - **Create with a Parent** places the new Subtask directly below its Parent. Create without one appends to the end, as today.
  - **Make Active / Move to Backlog** of a top-level Task appends it to the end of the other list, followed by its Open Subtasks (any depth) in their current relative order.
  - The Done and total counts come from the Device cache's id, state and Parent, without reading Closed Task files.
- **Task file (ADR-0021), breaking:**
  - A new front matter key `position` replaces `order`. It is a fractional key for the place in the whole Active or Backlog list. Equal keys tie-break by Item ID, and a move rewrites only the moved Task.
  - **Migration, repair on read:** if any Open Task has no `position`, `position`s are derived from today's tree order (top-level Tasks by `order`, each followed by its Subtasks pre-order) and written, and `order` is dropped. A file with `position` is never re-derived, so the migration runs once. It is deterministic, so Devices migrating at the same time agree.
  - The Device cache stores `position` instead of `order`.
  - ADR-0021 is amended with the new key and its meaning.
  - The commit is `feature!:`.
- **Merge hook (ADR-0020):** `position` is a scalar, merged per field like the others (newer `updated` wins on conflict). Nothing new.
- **Bindings:** the UniFFI and wasm Tasks surfaces change with the store (rows, move, set Parent). `move_to` and its "new Parent" argument go.
- **Drag:**
  - **Apple:** reordering stays the `List`'s `onMove`. The row's `draggable` and `dropDestination` (make a Subtask by dropping onto a Task) are removed. That drop never fired on iPhone, most likely because the `List`'s reorder drag took the long press; with the drop gone, the question is moot.
  - **Web:** the row drag keeps only "before this row" and "at the end"; "drop under" goes.
- **Edit sheet:** both clients gain a Parent picker listing Open Tasks, except the Task and its Subtree, plus "None". It sits beside the Blocked by picker.
- **Web shell:**
  - **Wide:** the persistent sidebar stays. The Settings link is pinned to its bottom instead of sitting among the Contexts.
  - **Phone widths** (the existing `phoneQuery`): the bottom tab bar is removed. Each Context's top bar shows a sidebar button that opens the Context list full screen, with Settings at its bottom; picking an entry closes it. No touch gesture code.
- **Web Settings:**
  - It is a page in the content area, no longer a `<dialog>`, at the path routes `/settings`, `/settings/tags` and `/settings/cloud-backing`, with server fallbacks (ADR-0018).
  - `Navigation` learns the Settings destinations next to the Contexts.
  - The structure matches the native root: Appearance inline, Tags, Cloud Backing. There is no Contexts group, as the web app has no Context settings yet.
- **Web Tasks screen:** at phone widths, Active/Backlog is a bottom bar above which the "+" floats. On wide screens it stays the segmented control at the top.
- **Superseded stories:**
  - in `.scratch/contexts/spec.md`: 2, 3, 6, 19, 20 (Mac unchanged) and 21
  - in `.scratch/tasks/spec.md`: 9, 10, 12, and the drag part of story 43 (moving under a Task now happens in the Edit sheet)
  - Its "manual order among siblings", "move (new Parent …, position among siblings)" and the `order` key are replaced as described here.

## Testing Decisions

- **Good tests check external behaviour only:** what listing returns after a sequence of operations, what the files contain, which routes show what. They never check private helpers or view internals.
- **Tasks store (Rust, in the source files), through its interface on a temporary folder:**
  - flat listing in `position` order
  - reorder that keeps the Parent
  - Set Parent: in the same list, across lists, to none, and refused for self and Subtree
  - Create with a Parent landing below it
  - Make Active / Move to Backlog appending the Parent then its Subtasks
  - Closed Subtasks absent, pending Done present
  - Done/total and Parent Title on rows
  - Prior art: the existing store tests (e.g. listing order, move fixtures, raw-file repairs).
- **Migration:** raw files with only `order` (nested, several levels, ties) list in today's tree order. After that they carry `position` and no `order`, and a second open rewrites nothing. A mix of migrated and unmigrated files is covered too. Prior art: the raw-file Sync-breakage tests.
- **Merge hook:** one case showing `position` merges as a scalar, in the existing byte-level merge tests.
- **Apple:**
  - `AppNavigationTests` for selection, remembering the last Context, the Settings destination and links
  - `TasksModelTests` for the flat rows and the Parent picker's candidates
  - `TasksUITests` for switching Active/Backlog via the bottom tabs and setting a Parent in the Edit sheet
  - layout checked by eye with `make screenshot DEVICE=iphone|ipad|mac`, in light and Dark mode
- **Web:**
  - vitest suites: `Navigation.test.ts` for the Settings routes, `TasksModel.test.ts` for flat rows, markers and the Parent picker
  - `ShellLayout` tests for the phone layout rule
  - the shell and Settings pages checked in a browser at wide and phone widths

## Out of Scope

- Tags, projects, filters or search in the sidebar
- Settings for Notes, Drawings or Bookmarks (they appear in Settings only once they have some)
- A Contexts group in the web Settings
- Custom swipe gestures in the web app
- Touch drag to reorder in the web app (mouse only, as today)
- Collapsing, or any tree view of Subtasks
- Showing Closed Tasks anywhere
- Navigating from a Subtask's marker to its Parent
- Supporting Devices that still run a version writing `order`

## Further Notes

- **Build order:**
  1. store and file format (`position`, migration, Set Parent, flat listing), with the ADR-0021 amendment
  2. bindings
  3. Apple Tasks list and Edit sheet
  4. Apple shell and Settings
  5. Apple Tasks bottom tabs
  6. web Tasks
  7. web shell and Settings routes
- **Update every Device:** a Device that still runs the old version ignores `position` and lists Tasks in its old order until it is updated.
- **wasm size:** report the `.wasm` growth (raw and `gzip -9`) when the web part lands, as in ADR-0016.

## Comments

- Partly superseded on Apple by [ui-coherence](../ui-coherence/spec.md): Context tabs instead of the sidebar, Settings as a sheet, the Tasks title menu instead of the bottom bar.
