# Filter navigation: the Filters list as Tasks' home, Filters in the sidebar

Status: ready-for-agent
**ADRs:** ADR-0018, ADR-0024, ADR-0025

## Problem Statement

Switching Filters is easy to miss. On iPhone and iPad it hides behind the shown Filter's Title as a title menu, where "Filters" looks like one more Filter. On the Mac it's a segmented control in the toolbar that doesn't scale beyond a few Filters and has no clear place to manage them. Only Favorites can be reached in one step; every other Filter takes a detour through the Filters list. The web app has the same bar with the same problems.

## Solution

The **Filters list** is the home of the Tasks Context everywhere, and every Filter can be reached in one step. **Favorites** are retired.

- **iPhone (and narrow or folded iPad):** Tasks opens on the Filters list; tapping a Filter pushes its Tasks with a "‹ Filters" back button. The last list reopens at launch, as in Mail.
- **iPad and Mac:** Tasks becomes a foldable section in the Contexts sidebar: a "Filters" row (the Filters list), then every Filter in the Filters list's order with how many Tasks it matches. The title menu and the segmented control go.
- **Creating Filters**, only within Tasks: a "+" in the Filters list's toolbar, a "+" on the sidebar's Tasks section, "New Filter…" in Filter rows' context menus, and File › New Filter (⇧⌘N).
- **Web:** the same, at wide and at phone widths, without a keyboard shortcut.

## User Stories

### Filters list

1. As a user, I want the Tasks Context to open on the Filters list when I have no last list, so that I always start from every Filter.
2. As a user, I want the Filters list to show every Filter in my order with how many Tasks it matches, so that I see where work waits.
3. As a user, I want to reorder Filters by dragging in the Filters list, so that the most important ones come first everywhere.
4. As a user, I want that order Synced, so that every Device and the sidebar show the same order.
5. As a user, I want a "+" in the Filters list's toolbar, so that creating a Filter has one obvious place.
6. As a user with no Filters, I want the Filters list's empty state to offer creating one, so that an empty list isn't mistaken for a failure.
7. As a user, I want no Favorite mark on Filters anymore, so that there is one less concept to manage.

### iPhone

8. As an iPhone user, I want tapping a Filter in the Filters list to push its Tasks, so that a Filter is one tap away.
9. As an iPhone user, I want a "‹ Filters" back button on every Filter, so that I always know how to reach the others.
10. As an iPhone user, I want the edge swipe to go back to the Filters list, so that it works like any iOS stack.
11. As an iPhone user, I want tapping the Tasks tab again to return to the Filters list, so that it behaves like other iOS apps.
12. As an iPhone user, I want the last list I used to reopen at launch, pushed over the Filters list, so that I continue where I was, as in Mail.
13. As an iPhone user, I want no title menu, so that the title is just the Filter's Title.
14. As an iPhone user, I want the Sort menu on a Filter's screen as today, so that ordering stays at hand.

### iPad and Mac sidebar

15. As an iPad or Mac user, I want Tasks as a section in the Contexts sidebar, so that Filters sit where I navigate anyway.
16. As an iPad or Mac user, I want a "Filters" row first in that section, so that the Filters list is always one click away.
17. As an iPad or Mac user, I want every Filter as a row under it, in the Filters list's order, so that each is one click away.
18. As an iPad or Mac user, I want each Filter row to show how many Tasks it matches, and nothing at 0, so that I see where work waits without noise.
19. As an iPad or Mac user, I want to fold the Tasks section with a disclosure chevron, so that many Filters don't crowd the other Contexts.
20. As an iPad or Mac user, I want the section to start unfolded at every launch, so that the Filters are visible by default.
21. As an iPad or Mac user, I want a "+" on the Tasks section on hover or while Tasks is selected, so that I create a Filter where I see them.
22. As an iPad or Mac user, I want the sidebar's rows not to reorder by dragging, so that the order stays the one Synced from the Filters list.
23. As an iPad or Mac user, I want no title menu and no segmented control, so that Filters are switched in one place.
24. As an iPad or Mac user, I want the last list selected again at launch, so that I continue where I was.
25. As an iPad user, I want the sidebar shown by default, so that the Filters are visible.
26. As an iPad user, I want a narrow window, or a folded sidebar, to give the iPhone layout, so that the Filters stay reachable.
27. As a Mac user, I want the Sort menu in the toolbar while a Filter is shown, so that ordering stays at hand.

### Creating, editing and Deleting

28. As a user, I want "New Filter…" in the context menu of every Filter row, in the sidebar and in the Filters list, so that creating is close wherever I am.
29. As a user, I want Edit and Delete beside it in that menu, so that I manage a Filter from where I see it.
30. As a Mac or iPad user with a keyboard, I want File › New Filter with ⇧⌘N, so that I create a Filter without the pointer.
31. As a Mac or iPad user, I want New Filter greyed out outside Tasks, so that it never creates something out of context.
32. As a user, I want a new Filter selected once saved (pushed on iPhone), so that I see what it matches right away.
33. As a user, I want a new Filter at the end of the order, so that my order isn't disturbed.
34. As a user, I want the Filters list shown when the open Filter is Deleted, here or by Sync, so that I never look at a Filter that is gone.
35. As an iPhone user, I want the stack to pop back to the Filters list in that case, so that the back button never leads nowhere.

### Launch and links

36. As a user, I want each Device to remember its own last list, so that each opens where I left it.
37. As a user whose last Filter was Deleted, I want the Filters list at launch, so that nothing breaks.
38. As a user, I want `penta://` links to a Task to open it over the shown Filter if it shows the Task, else over the first Filter in order that does, so that links work without Favorites.

### Web app

39. As a web user on a wide screen, I want the same Tasks section in the Contexts sidebar, with the "Filters" row, the Filters, their counts and the "+" on hover or while Tasks is selected, so that it matches the native app.
40. As a web user on a wide screen, I want the Filter bar at the top gone, so that Filters are switched in one place.
41. As a web user on a wide screen, I want the Tasks section to start unfolded, so that it matches the native app.
42. As a web user on a phone-sized screen, I want Tasks to open on the Filters list at `/tasks/filters`, so that it works like the iPhone.
43. As a web user on a phone-sized screen, I want a Filter at `/tasks/filter/<id>` with a "‹ Filters" back link, so that I can return to the list.
44. As a web user, I want the browser's back button to do the same as "‹ Filters", so that navigation feels native to the browser.
45. As a web user, I want `/tasks` to open the last list of this browser, else the Filters list, so that it behaves like the native app.
46. As a web user, I want "New Filter…", Edit and Delete in a Filter row's menu (right click, long press), and no Favorite entry, so that it matches the native app.
47. As a web user, I want no keyboard shortcut for New Filter, so that the browser's own ⇧⌘N keeps opening a private window.
48. As a web user, I want resizing between wide and phone widths to switch layouts without a reload, as today, so that the layout always fits.

### Files and Sync

49. As a user with Filters marked as Favorites, I want them to keep working and to appear like every other Filter, so that updating loses nothing.
50. As a user with older Devices, I want new Filter files to stay readable by them, so that Sync keeps working during the update.

## Implementation Decisions

- **Tasks store (`penta-tasks`):** Favorite goes: the `favorite` field of a listed Filter and setting it are removed. New Filter files are written without `favorite:`; existing files keep the line, read by nothing, until a rewrite drops or keeps it as the file layer does for unknown fields. Older Devices read a missing `favorite` as false. ADR-0024 gets an "Amended" note; no new ADR.
- **Tasks models (Apple and web):** the bar, its entries and the "first Favorite" fallback go. The shown list is the Filters list or a Filter. Launch opens the Device's last list if it still exists, else the Filters list. A Deleted shown Filter falls back to the Filters list. A Task's home Filter (for links) is the shown Filter if it shows the Task, else the first Filter in order that does.
- **Apple shell:** stays one native `TabView(.sidebarAdaptable)`.
  - Tasks becomes a `TabSection` whose header only folds (not selectable). Its children: a "Filters" tab, then one tab per Filter in order, with the count as its badge (none at 0). `sectionActions` gives the "+". Tabs get no reorder customization.
  - The section starts unfolded; its fold state is not stored.
  - iPad defaults to the sidebar placement. In the compact tab bar (iPhone, narrow or folded iPad) Tasks is a single tab whose stack is rooted at the Filters list, with each Filter pushed; the Filter tabs are sidebar-only. Whether `defaultVisibility(.hidden, for: .tabBar)` works on the target OS, or the section's content must switch by size class, is for the implementer to verify.
  - The title menu (`tasksTitleMenu`) and the Mac's segmented `TasksBar` are removed.
- **Creating Filters:** one action in the Tasks model opens the Filter sheet; the toolbar "+", `sectionActions`, the row context menus and a File menu command (⇧⌘N, after New, disabled unless Tasks is the selected Context) all call it. Saving selects the new Filter.
- **Web:** follows the same model.
  - Wide: the Contexts sidebar gains a foldable Tasks section (starts unfolded) with the "Filters" row, the Filters with counts, and a "+" shown on hover or while Tasks is selected. The top bar goes.
  - Phone widths: the Tasks Context shows the Filters list or one Filter with a "‹ Filters" back link, using the existing routes `/tasks/filters` and `/tasks/filter/<id>`; history entries make the browser's back work (ADR-0018).
  - The Filters list's row menu loses Favorite and gains "New Filter…". No keyboard shortcut.

## Testing Decisions

- Test behaviour through public interfaces only: what a model lists, opens and falls back to; never view internals.
- **Tasks store (Rust, in-file tests):** listing no longer reports Favorite; new Filter files carry no `favorite:`; a file with `favorite: true` still reads and merges. Prior art: the Filter tests in the store's filters module.
- **Apple Tasks model (`TasksModelTests`):** launch opens the last list else the Filters list; the Filters are listed in order with counts; Deleting the shown Filter shows the Filters list; New Filter selects the saved Filter; a link's home Filter without Favorites. Replaces the Favorite and bar tests.
- **Apple UI (`TasksUITests`):** one test each for iPhone (Filters list → Filter → "‹ Filters"), the Mac/iPad sidebar (pick a Filter row), and New Filter from the toolbar "+". Replaces the title-menu tests. Run only these while iterating.
- **Web model and navigation (`TasksModel.test.ts`, `Navigation.test.ts`):** the same model behaviours as Apple; `/tasks` resolves to the last list else `/tasks/filters`.
- **Web DOM (browser tests):** the sidebar section lists Filters with counts and folds; the phone-width back link returns to the Filters list. Prior art: `RowMenu.browser.test.ts`.
- Check layouts by eye with `make screenshot SCREEN=tasks` on iphone, ipad and mac.

## Out of Scope

- Reordering Filters by dragging in the sidebar.
- Remembering the Tasks section's fold state.
- A web keyboard shortcut for New Filter.
- Migrating existing files to remove `favorite:`.
- Changes to Filter editing, Queries, Sort or Group by.

## Further Notes

- `TabSection` headers can't be selected, which is why the Filters list is a "Filters" row and not the Tasks header itself.
- Native sidebar reordering stores a per-Device order in `TabViewCustomization`, which the app can't read; that's why reordering stays in the Filters list.
- The Tasks glossary already defines **Filters list** and no longer has **Favorite**.

## Comments

- The Mac's sidebar is a `NavigationSplitView` with a `List`, laid out as in Mail: "Tasks", then "Filter List" (badge: how many Filters), then a foldable "Filters" group. A Mac `TabView` sidebar can't nest or fold sections, puts sections after loose tabs, and a Filter tab's stack appearing with a pushed path reset it, so Filters didn't open. iPad keeps the `TabView`: a nested section or a sectioned Context shows wrongly in the tab bar of a folded sidebar.
