# Multiple Windows on Mac and iPad

Status: ready-for-agent
**ADRs:** ADR-0046, ADR-0039, ADR-0043

## Problem Statement

penta has one window. On a Mac or an iPad the user can't keep their Tasks beside a Note, read a Book while sketching a Drawing, or compare two Notes side by side. They have to switch Contexts back and forth in the one window and lose their place each time.

## Solution

On Mac and iPad, the user opens as many Windows as they like (⌘N, File → New Window, or the system's own ways on iPad). Each Window is a complete penta: its own Context, open Item, Tasks list, Tag filters, sheets and Command Menu. All Windows show the same Items and see each other's changes. An Item is open in at most one Window: opening it anywhere else brings that Window to the front. Menu commands act on the Window in front. iPhone and the web app keep one window.

## User Stories

### Opening Windows

1. As a Mac user, I want ⌘N and File → New Window to open a new Window, so that I can work in two places at once.
2. As an iPad user, I want to open more Windows in the ways iPadOS offers (the app's menu, ⌘N, the Dock, App Exposé), so that I can use penta in Split View and Stage Manager.
3. As a user, I want a new Window to show the Context of the Window in front, so that I continue where I am, as a new Safari tab does.
4. As a user, I want a new Window to open on that Context's list, with no Item open, so that it doesn't clash with the Item open in the other Window.
5. As a Mac user, I want new Windows staggered and sized by macOS, so that they behave like every other app's windows.
6. As a Mac user on first launch, I want the first Window at 1280 × 800 pt as today, so that the desktop layout shows.
7. As a Mac user, I want to merge Windows into tabs (Window → Merge All Windows), so that I can keep them in one frame.

### Working in a Window

8. As a user, I want to switch Contexts in one Window without the others following, so that each Window keeps its own work.
9. As a user, I want to open an Item in one Window while another Window shows a different Item, so that I can work on both.
10. As a user, I want each Window to keep its own Tasks list or Filter, so that I can see Today in one Window and a Project in another.
11. As a user, I want each Window to keep its own Tag filter in Notes and Bookmarks, so that narrowing one list doesn't narrow the other.
12. As a user, I want sheets (a Task's sheet, Save Bookmark, Settings on iPad, Tag pickers) shown only in the Window I opened them in, so that the other Window stays usable.
13. As a user, I want the Command Menu to open only in the Window I opened it in, so that typing goes where I look.
14. As a user, I want a confirmation ("Task added") shown in the Window where I did it, so that I see what my action did.
15. As a user, I want each Window to keep its own undo history, so that ⌘Z undoes what I just did there.
16. As a Mac user, I want each Window titled by its open Item, or else by its Context ("Tasks"), so that I tell Windows apart in the Window menu and Mission Control.

### One Window per Item

17. As a user, I want opening an Item that is open in another Window to bring that Window to the front, so that I never edit the same Drawing, Note or Task in two places and lose changes.
18. As a user, I want that rule for every Item (Tasks, Notes, Drawings, Bookmarks' Articles, Books), so that it works the same everywhere.
19. As a user, I want the Window I opened it from to stay as it was when the other one comes to the front, so that nothing changes behind my back.
20. As a user, I want an Item that is closed in one Window to be free to open in any other, so that the rule doesn't get in the way.
21. As a user, I want an Item that is Deleted in one Window to close in the Window where it is open, back to that Context's list, so that I never edit something that's gone.
22. As a user, I want changes made in one Window (a new Task, a renamed Note, a new Tag, a Theme) to show in all the others, so that every Window is up to date.

### Routing from outside

23. As a user, I want a `penta://` link to open in the Window in front, so that it shows where I am looking.
24. As a user, I want a `penta://` link to an Item open in another Window to bring that Window to the front, so that the one-Window rule holds.
25. As a user, I want a tap on a due notification to open the Task in the Window in front, or bring forward the Window where it is open, so that it works like a link.
26. As a user, I want a Bookmark or Book handed over by the Share extension, or a `.excalidraw` file opened from Finder or Files, to show in the Window in front, so that it appears where I look.
27. As a user, I want Command Menu results (an Item, a Context) to follow the same rules, so that every way of opening an Item behaves alike.

### Menu commands

28. As a Mac user, I want the Go, Filter, Reader, Canvas, Import, Drawing File, Appearance and Format menus to act on the Window in front, so that a shortcut never changes a Window I'm not looking at.
29. As an iPad user with a keyboard, I want the same for the commands I have, so that shortcuts behave as on the Mac.
30. As a user, I want a menu command that only makes sense in one Context (e.g. a Filter's) disabled when the Window in front shows another, so that it doesn't act somewhere unseen.

### Closing and relaunching

31. As a Mac user, I want penta to keep running when I close its last Window, and a click on its Dock icon to open a new one, so that it behaves like other Mac apps.
32. As a Mac user, I want penta to relaunch with a single Window on the last Context used, with no Item open, so that it starts as it does today.
33. As a user, I want the last Context used to be the one I switched to last, in whichever Window, so that relaunching picks up where I was.
34. As an iPad user, I want iPadOS to bring my Windows back as it does for other apps, each on its own Context, so that penta follows the system.

### Unchanged

35. As an iPhone user, I want the app to behave exactly as today, so that nothing changes on my phone.
36. As a Mac user, I want a single Settings window (⌘,), so that settings aren't duplicated.
37. As a user, I want Cloud Backing to Sync once for the whole app, not per Window, so that more Windows don't mean more work or conflicts.

## Implementation Decisions

- **Window state split.** Each shared model keeps only data and data operations: Tasks, Filters and Tags in Tasks; Notes; Bookmarks; Books, Library sort, Highlight Colors; Drawings; Reader settings; Themes; Cloud Backing. Everything about what a Window shows moves into one per-Window state, created for each Window and passed into its view tree:
  - the selected Context, Settings sheet, Command Menu, confirmation (now in `AppNavigation`)
  - the Tasks list or Filter, the Task sheet, adding a Task, the pending Filter request
  - the Tag filter, open Note, Note being revealed, new Note (Notes)
  - the Tag filter, open Bookmark, Bookmark details (Bookmarks)
  - the open Book, choosing files (Books)
  - the open Drawing, and file picking (Drawings: `Gallery` splits into the shared Drawings with their thumbnails and Sync status, and the per-Window open Drawing)
- **Remembering the last Context** stays in the per-Window navigation state: every Context switch, in any Window, writes it; a new launch reads it.
- **New module: the open-Items record** (app-wide). It knows which Window has which Item open. Its interface, roughly: *open Item X in Window W* answers either "opened in W" or "already open in Window V" (the caller brings V to the front); *close in W*; *Window W closed* frees its Items; *Item X Deleted* tells the Window holding it to close it. An Item is keyed by Context and Item ID.
- **One entry point for opening Items.** `AppLinks` is the router every way of opening goes through: tapping a row, `penta://` links, due-notification taps, Share-extension handoffs, opened files, Command Menu results. It is created per Window and consults the open-Items record. Bringing another Window to the front uses SwiftUI's window and scene APIs.
- **Routing to the Window in front.** Links, notification taps, handoffs and opened files are handled by the Window that is key (Mac) or foreground-active (iPad); exactly one Window acts on each.
- **Menu commands** take their targets from the focused Window (focused scene values) instead of the app-wide models. A command with no target there is disabled.
- **Scenes.** Mac: the single `Window` becomes a `WindowGroup`. Window restoration is off, so a relaunch opens one Window. The app doesn't quit when the last Window closes. The `Settings` scene stays single. iPad: the app declares multiple scenes and iPadOS restores them. iPhone: unchanged, one scene.
- **New Window** comes from the system (File → New Window, ⌘N), opened with the Context of the Window in front. ⌘N is free: the add buttons use plain N, and New Filter uses ⌘⇧N.
- **Window frame on Mac:** first-launch sizing keeps 1280 × 800 pt; the frame-autosave key follows the new scene. Later Windows are placed by macOS.
- **Window title on Mac:** the open Item's title, otherwise the Context's name.
- **Undo** is per Window, from the system's per-window undo manager.
- **Domain:** "Window" is in the app GLOSSARY. ADR-0046 records the decision.

## Testing Decisions

- Test external behaviour only: what a Window shows and what opens where, not how the state is stored.
- **Main seam: the open-Items record together with `AppLinks`.** Unit tests build two per-Window states over the same shared models and check:
  - opening an Item in one Window, then in the other, brings the first one forward and leaves the second unchanged;
  - closing frees the Item for the other Window;
  - Deleting an Item closes it in its Window;
  - a link or notification tap follows the same rule;
  - switching Context or Tag filter in one Window leaves the other unchanged;
  - a change in the shared data shows in both.
- The split models keep their existing unit tests, moved to whichever side owns the behaviour. Prior art: `AppNavigationTests`, `TasksModelTests`, `NotesModelTests`, `BookmarksModelTests`, `LibraryModelTests`, `GalleryTests`, `CommandRunnerTests`.
- **One Mac UI test:** open a second Window, switch its Context and check the first keeps its own; open the same Note in both and check the first Window comes forward. Prior art: `ContextTabsUITests`, `NotesUITests`. No iPad UI test: opening a second scene there can't be scripted reliably.
- Every existing unit and UI test passes unchanged in behaviour (`make check`, the full `make test-ui` once at the end).

## Out of Scope

- "Open in New Window" for an Item (context menu, dragging an Item out on iPad): a later spec.
- Multiple windows or tabs in the web app.
- iPhone.
- Live sync of edits between Windows, and the same Item open twice.
- Restoring several Windows, or a Window's open Item, on a Mac relaunch.
- Changes to the Rust core, the stores or Cloud Backing.

## Further Notes

- Suggested order, each a commit of its own and done test-first:
  1. Split the Window state (no visible change).
  2. Menu commands on the focused Window.
  3. Turn on multiple Windows, with the open-Items record and routing.
- The CLI (ADR-0043) and the app may already write the same folders at once; more Windows don't change that, since all of them share one set of models and one Sync.
