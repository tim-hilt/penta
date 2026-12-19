# Contexts: the five-Context shell, Item IDs, one Sync engine and Books

Status: ready-for-agent
**ADRs:** ADR-0001, ADR-0003, ADR-0009, ADR-0011, ADR-0014, ADR-0015, ADR-0016

## Problem Statement

penta is meant to hold Tasks, Notes, Drawings, Bookmarks and Books, but the app is still only a Drawing app: it opens on the Gallery, has no way to reach any other Context, and its code, folders and Sync assume Drawings are all there is. The user's Books live in a separate app (Leaf) with its own Library, its own Cloud Backing and its own Connect, its files hidden away where Files and Finder can't show them. Nothing in either app can be linked to: a Drawing is known only by its name, which changes when it is renamed, and the web app has no URLs beyond its start page.

## Solution

One app with five Contexts in a fixed order: Tasks, Notes, Drawings, Bookmarks, Books. On iPhone they are a tab bar; on iPad a tab bar that expands into a sidebar; on Mac a sidebar; in the web app a sidebar, or a bottom tab bar at phone widths. Drawings works as today, and Books is the full former Leaf reader (Gallery, Reader, Markup, Document Search, Cloud Backing). Tasks, Notes and Bookmarks show a native "Coming soon" placeholder. Opening a Drawing or a Book fills the whole window for focused work; going back returns to its Context.

Every Item gets a random **Item ID** for life, and every Context and Item has a link: `/<context>/<id>` in the web app's address bar, `penta://<context>/<id>` on Apple devices.

Each Context keeps its Items as plain, visible files in its own folder (`Drawings/`, `Books/`) in Documents, and in `penta/<Context>/` with the Cloud Provider. One Connect covers the whole app, and one Sync engine Syncs every Context folder, each with its own merge rule. A Delete wins over edits made elsewhere at the same time, in every Context.

## User Stories

### Switching Contexts

1. As a user, I want the five Contexts always one tap away, so that I can move between my Tasks, Notes, Drawings, Bookmarks and Books without hunting.
2. As an iPhone user, I want the Contexts in the native bottom tab bar, so that switching feels like any other iOS app. *(Superseded by .scratch/navigation-overhaul/spec.md)*
3. As an iPad user, I want the native tab bar that I can expand into a sidebar, so that I choose between compact and roomy navigation. *(Superseded by .scratch/navigation-overhaul/spec.md)*
4. As a Mac user, I want the Contexts in a sidebar, so that the app looks like Mail, Notes or Finder.
5. As a web app user on a wide screen, I want a sidebar with icons and names, so that the web app matches the native layout.
6. As a web app user on a phone-sized screen, I want a bottom tab bar, so that the Contexts stay within thumb reach. *(Superseded by .scratch/navigation-overhaul/spec.md.)*
7. As a user, I want the Contexts in the order Tasks, Notes, Drawings, Bookmarks, Books, so that Bookmarks and Books, which both hold things to read and mark up, sit next to each other.
8. As a user, I want each Context marked by a recognisable icon (checklist, note, scribble, bookmark, books), so that I find it at a glance.
9. As a user, I want each Context to remember where I was inside it while I visit another, so that switching back doesn't lose my place.
10. As a returning user, I want the app to open on the Context I used last, so that I continue where I left off.
11. As a first-time user, I want the app to open on Tasks, so that it starts somewhere sensible.
12. As a user, I want the last Context remembered per Device, so that my phone and my Mac can each open where I use them.
13. As a Mac user, I want ⌘1 to ⌘5 to switch Contexts, listed in the menu bar, so that I switch without the mouse.
14. As a Mac user with a Drawing or Book open, I want ⌘1–⌘5 disabled, so that I don't leave focused work by accident.
15. As a user, I want Tasks, Notes and Bookmarks to show a native empty state with their icon, name and "Coming soon", so that I know they exist and aren't broken.

### Focused work

16. As a user opening a Drawing, I want the Canvas to fill the whole window, with the tab bar or sidebar hidden, so that I can draw without distraction.
17. As a user opening a Book, I want the Reader to fill the whole window, so that I can read without distraction.
18. As a user finishing a Drawing or a Book, I want back to return to that Context's Gallery, so that I'm where I came from.

### Settings

19. As an iPhone or iPad user, I want a gear in the same toolbar spot of every Context's first screen, so that Settings is always found the same way. *(Superseded by .scratch/navigation-overhaul/spec.md)*
20. As a Mac user, I want Settings on ⌘, as today, so that it works like every Mac app.
21. As a web app user, I want a gear in the sidebar or tab bar area, so that Settings is reachable from every Context. *(Superseded by .scratch/navigation-overhaul/spec.md.)*
22. As a user, I want one Settings for the whole app, with Cloud Backing, Appearance and each Context's own options (Page Style, Page Colors, Highlight Colors for Books), so that I configure everything in one place.
23. As a user, I want one Appearance for the whole app, Books included, so that light and dark never disagree between Contexts.
24. As a Books reader, I want the Page Style option "Match Appearance", so that dark pages follow the app's Appearance.

### Links

25. As a web app user, I want each Context to have its own address (`/drawings`), so that I can bookmark it in my browser and open it directly.
26. As a web app user, I want each open Item to have its own address (`/drawings/<id>`), so that I can link straight to a Drawing.
27. As a web app user, I want the browser's back and forward buttons to move between the Contexts and Items I visited, so that the web app behaves like a website.
28. As a web app user, I want a link I open in a new tab to work even on my first visit, so that links I shared with myself are reliable.
29. As a web app user, I want links to keep working offline once the app is cached, so that links don't depend on the network.
30. As a web app user, I want a link to an Item that doesn't exist (deleted, or not Synced yet) to land on its Context's Gallery, so that a dead link isn't a dead end.
31. As an Apple user, I want `penta://<context>` and `penta://<context>/<id>` to open the app on that Context or Item, so that links work across my Apple devices too.
32. As a user, I want links to keep working after I rename a Drawing, so that renaming never breaks anything.

### Item IDs

33. As a user, I want every Item to get an Item ID when it is created, so that it can be linked to from the start.
34. As a user, I want a Drawing's Item ID to stay the same through renames, edits and Sync, so that links stay valid.
35. As a user who drops an `.excalidraw` file into the Drawings folder or re-saves one with excalidraw.com, I want the app to give it an Item ID when it has none, so that every Drawing can be linked to.
36. As a user who copies a Drawing in Finder, I want the copy to get its own Item ID, so that the two never get mixed up.
37. As a user, I want my Drawings to stay readable by excalidraw.com, so that the Item ID doesn't cost interoperability.
38. As a user, I want a Book's Item ID to stay the same when I rename its file in Finder, so that renames don't lose my Markup.
39. As a user, I want a Book whose file I edit outside the app (keeping its name) to keep its Item ID and Markup, so that an outside edit doesn't lose my Highlights.
40. As a user, I want a file that was both renamed and edited outside the app to become a new Book, so that the app never guesses wrong.

### Files you can see

41. As a user, I want my Drawings in a `Drawings` folder and my Books in a `Books` folder in the app's Documents (Files on iPhone and iPad, Finder on Mac), so that I can find, back up and open them with other apps.
42. As a user, I want my Books kept as the original PDF and EPUB files under their original names, so that they are usable outside the app.
43. As a user importing a Book whose file name is already taken, I want the new one saved as "<name> 2", so that nothing is overwritten.
44. As a user importing a File I already have, I want the existing Book opened instead of a duplicate added, so that my Library stays clean.
45. As a user, I want a Book's Markup and Reading Progress kept beside the Books in a hidden folder, so that the Books folder shows only my Books.
46. As a web app user, I want the same per-Context folders in the browser's storage, so that both clients see the same layout.

### Cloud Backing

47. As a user, I want to Connect one Cloud Provider for the whole app, so that all my Contexts are backed up with one sign-in.
48. As a user, I want each Context in its own folder with the Cloud Provider (`penta/Drawings`, `penta/Books`), so that the cloud looks like my Device.
49. As a user, I want my Drawings in the cloud to stay plain `.excalidraw` files and my Books plain PDFs and EPUBs, so that I can use them from other tools.
50. As a user, I want Highlights, Comments and Reading Progress made on different Devices merged, so that nothing is lost.
51. As a user, I want my Reading Progress to come from the Device I read on most recently, so that I continue where I actually stopped.
52. As a user, I want Custom Colors added on two Devices both kept, so that no color disappears.
53. As a user, I want a Custom Color I removed to stay removed even if another Device used it meanwhile, so that removal is respected.
54. As a user, I want my Default Highlight Color to be the one I picked last on any Device, so that it follows my latest choice.
55. As a user who imported the same File on two Devices before they Synced, I want one Book with the Markup of both, so that I don't get duplicates.
56. As a user, I want a Delete to win over edits made elsewhere at the same time, in every Context, so that what I decided to get rid of is gone everywhere.
57. As a user, I want Items I added on another Device without ever Syncing them to be uploaded, not deleted, so that a Delete only removes what was deleted.
58. As a web app user, I want Cloud Backing to Sync every Context folder, Books included, so that my web Device holds everything too.
59. As a user, I want Sync status and progress to cover all Contexts, so that I know when everything is up to date.

### Books

60. As a reader, I want the Books Context to offer everything Leaf did: Gallery with Covers, sorting, Library Search, Import, Delete, Reader for PDF and EPUB, Table of Contents, Jump and Back, Document Search, Highlights with Comments, Page Style and Page Colors, Immersive Mode, Reading Progress, so that I can archive Leaf.
61. As a reader, I want what I write on a Highlight or a spot in a Book called a Comment, so that it isn't confused with a Note.
62. As a reader, I want to Delete a Book (after confirming) on every Device, so that it leaves my Library completely.
63. As a web app user, I want the Books Context to say "Not available on the web yet", so that I know why I can't read there.
64. As a reader, I want papers and other non-book PDFs to be at home in Books, so that one place holds everything I read.

### Development

65. As a developer, I want each Context's logic in its own crate and a small shared base crate, so that Contexts stay independent and the shared code exists once.
66. As a developer, I want one glossary per Context and a map of them, so that each Context speaks its own language without clashes.
67. As a developer, I want each Context's client code in its own folder, so that I find a Context's code in one place.
68. As a developer, I want commit messages prefixed (`feature:`, `feature!:`, `fix:`, `chore:`) and release notes generated from them, so that versions and changelogs come for free.
69. As a developer, I want as few dependencies as possible, so that the app stays small and the code stays ours.

## Implementation Decisions

### Crates

- **`penta-base`** (new, no dependencies): the JSON reader and writer of ADR-0009, base64, SHA-256 and the random generator (today's SplitMix64 seeded from std's `RandomState` and the clock), plus the Item ID: `ItemId::new()` returns 12 lowercase base32 characters (60 bits); parsing accepts exactly that shape. Every other crate takes these from here; copies elsewhere are removed.
- **`penta-core` becomes `penta-drawing`**, unchanged in behaviour. The Drawings glossary and the Drawing-only ADRs (0002–0010, 0013) move beside it, keeping their numbers; references to them are updated.
- **`penta-books`** (new): the former Leaf core, copied without history. Its Automerge sync, Library document, chunks, its own Cloud Providers, OAuth and storage interface are dropped; its file layout is replaced (see Books storage). Dependencies: automerge, serde_json, sha2, base64, hex and getrandom go (`penta-base` covers them); quick-xml, miniz_oxide and unicode-normalization stay, each with a one-line reason in its manifest. Its glossary and still-valid ADRs (native PDF rendering, the core parsing EPUBs, EPUB positions by text offset, Document Search matches in the core, reading order in the core, Import reading through a reader, system TLS on Apple, dark pages by post-processing, Document details on the Device, Reading Progress without history) move beside it, renumbered from 0001, with no mention of Leaf. Renames: Document → Book, Note → Comment, Theme → Appearance, Remove → Delete; cloud terms are dropped (they are app-wide).
- **`penta-cloud`** is the single place for cloud concerns: storage interface, Cloud Providers, OAuth and credentials, schedule and status, and the one Sync engine.
- **`penta-bindings`** is the only UniFFI library and XCFramework (two Rust static libraries can't be linked into one app); it exposes the drawing, books, base and cloud surfaces. The web bindings depend on base, drawing, books (merge only) and cloud without `native`.
- The ADR-0009 "no dependencies" check in the Makefile applies to `penta-base` and `penta-drawing`.

### The Sync engine across Contexts

- The engine Syncs a set of Context folders. Each local Context folder is matched with `penta/<Context>/` at the Cloud Provider. Each Context supplies a **merge hook**: given the base (last-Synced bytes), local and remote bytes of a file, it returns the merged bytes, or says the file is opaque (never merged: Book Files, which are never edited in the app). Drawings: today's per-Element merge (ADR-0011). Books: the state merge below.
- **A Delete wins** in every Context: a Device that finds a file missing in the cloud that it had at its last Sync deletes its local copy, even if it changed it since. A local file without Sync state (never Synced) is uploaded. This replaces "edit wins over delete"; the tests asserting the old rule are rewritten to the new one.
- Everything else in the engine stays: step machine (ADR-0016), stamps, first meeting with the next free name, healing lost writes, idle polls costing one listing per folder.
- Sync state is kept per Context folder. Progress and status report all folders together.
- Both clients Sync every Context folder, Books included (the web app stores Book Files it can't open yet).

### Item IDs

- **Drawings**: a top-level `"id"` string property in the `.excalidraw` JSON, kept by the core like any other property. On listing, a Drawing without an ID, or with an ID another Drawing of the Device already has, gets a new one written (the file with the newer modification time is the one changed). A Drawing is opened, linked and tracked by its Item ID; its name stays the file name.
- **Books**: the Item ID is random at Import and lives only in the Book's state file (the File is never changed).

### Books storage

- Book Files sit unchanged in the Books folder under their original names; a taken name gets " 2" (then " 3"...).
- A Book's state is one hidden JSON file per Book, `.state/<id>.json` in the Books folder, holding its file name, the File's SHA-256, Date Imported, Highlights, Comments and Reading Progress with Last Read. Custom Colors and the Default Highlight Color are in `.state/preferences.json`.
- Matching Files to state on listing: by file name; failing that, by SHA-256 (renamed outside the app; the state's file name is updated); failing both, a new Book with a new Item ID. A state whose File is gone is a deleted Book.
- Import of a File whose SHA-256 a Book already has opens that Book. Two state files with the same SHA-256 (the same File imported on two Devices before Sync) merge into the lower Item ID; the other is deleted.
- **Books merge hook**: Highlights and Comments by their ids, each field by its latest change; a Highlight or Comment deleted on one side stays deleted; Reading Progress and Last Read together, the newest Last Read wins; Custom Colors are united, a removal wins over concurrent use; the Default Highlight Color is the latest set.

### Apple shell

- The window's root is a `TabView` with `.tabViewStyle(.sidebarAdaptable)` and five tabs in the fixed order, SF Symbols `checklist`, `note.text`, `scribble.variable`, `bookmark`, `books.vertical`, with system defaults per platform.
- **One navigation model** owns the selected Context, the open Item per Context, the last Context (user defaults, per Device) and links: it turns `penta://<context>[/<id>]` into state and back. `onOpenURL` feeds it; an unknown Context is ignored, an unknown Item ID shows the Context's Gallery.
- An open Drawing or Book covers the whole window (the tab bar and sidebar hidden); back returns to the Context.
- A "Go" menu on Mac lists the five Contexts with ⌘1–⌘5, disabled while an Item is open.
- Settings: a gear in the root toolbar of every Context on iPhone and iPad; `Settings` scene on Mac. One Settings view holds Cloud Backing, Appearance and a Books section (Page Style, Page Colors, Highlight Colors).
- Placeholders are `ContentUnavailableView` with the Context's icon, name and "Coming soon".
- Client code is grouped per Context (Drawings, Books) with the shell at the top level; the former Leaf Swift client becomes the Books folder, its Settings merged, its own Cloud Backing UI removed, using the app's Cloud Backing model.
- The bundle keeps its single window. *(Superseded by ADR-0046: multiple Windows on Mac and iPad.)*

### Web shell

- The shell renders the five Contexts as a sidebar, switching to a bottom tab bar under the existing phone media query, which moves from the Drawing layout into the shell. Icons are hand-written inline SVGs; no icon library, no UI framework.
- **One navigation module** owns routes: `/` redirects to the last Context (`localStorage`, per Device), `/<context>` and `/<context>/<id>` map to state, switching Contexts and opening or closing an Item push History entries, `popstate` restores state. An unknown Item ID shows the Context's Gallery and replaces the History entry.
- Serving: busybox `httpd` gets `E404:index.html`, so a first-visit deep link renders the app (with status 404); the service worker answers every navigation with the cached `index.html`; the dev server becomes a small `Bun.serve` with a catch-all to `index.html`. All asset URLs become absolute so they load under nested paths.
- Books shows "Not available on the web yet"; Tasks, Notes, Bookmarks "Coming soon". WebGPU stays required for the whole app (ADR-0015).
- Client code is grouped per Context, shell at the top level.

### Process

- Commit prefixes as written in the agent instructions, and a `cliff.toml` generating the changelog and next version from them.

### ADRs to write

- Contexts are crates over a shared `penta-base`; one bindings library (amends ADR-0001, ADR-0009).
- One visible folder per Context and one Sync engine with per-Context merge hooks; a Delete wins (supersedes parts of ADR-0003 and ADR-0011).
- Item IDs: random, 12 base32 characters; in the Drawing's JSON, in the Book's state file.
- Web path routes with `httpd` and service worker fallbacks rather than hash routes.

## Testing Decisions

- Tests check behaviour seen from outside: files on each Device and in the cloud, what a Context or the navigation model shows, which Item is open. Not how state is stored inside, or the order of a step's requests. Written test-first.
- **Seam 1, existing: `penta-cloud`'s multi-Device Sync integration tests** over a shared directory storage, extended to several Context folders: one-sided changes per folder, Drawing merges unchanged, Delete winning over a concurrent edit (rewritten from the old rule), never-Synced files uploaded, Books state merges (Highlights, Comments, Reading Progress, preferences), double imports merged into the lower Item ID, Book Files transferred but never merged, idle polls costing one listing per folder. Prior art: the existing sync and problems tests.
- **Seam 2, existing: each Rust crate's tests** inside its source files: Item ID shape and uniqueness in `penta-base`; Drawing ID assignment and duplicate handling in `penta-drawing`'s Drawing listing; Book matching (name, hash, new), Import dedupe and name collisions in `penta-books`. Leaf's core tests come along, adapted to the new layout; the existing core integration tests run unchanged after the rename.
- **Seam 3, new: the navigation model, once per client.** Swift unit tests and Vitest tests drive it with links and user actions and check the selected Context, the open Item, History entries (web), the last Context restored at launch, unknown Contexts and Item IDs, and ⌘1–⌘5 availability (Mac). Prior art: `NavigationTests.swift`, `Gallery.test.ts`, `OpenDrawing.test.ts`.
- **Existing app tests**: the Drawing store and Gallery tests on both clients cover Item IDs and the `Drawings` folder; the XCUITest Gallery flow starts in Drawings via its tab; Leaf's Swift tests move with the Books client. `make screenshot` opens the sample Drawing as today.

## Out of Scope

- Any Tasks, Notes or Bookmarks functionality beyond the placeholder.
- Reading Books in the web app (pdf.js or similar).
- Search, a ⌘K command palette, tags, projects or groupings in the sidebar.
- Cross-Context Links between Items (Item IDs prepare them).
- Migrating existing data: Drawings in old folders and the user's existing Leaf Library, Markup and Reading Progress are moved or re-imported by hand.
- Universal links on a domain.
- Supporting browsers without WebGPU.
- Changing Drawing editing, rendering or the `.excalidraw` format beyond the `"id"` property.
- Removing the remaining Books dependencies (quick-xml, miniz_oxide, unicode-normalization).

## Further Notes

- Glossary terms used here are defined in the root glossary (Context, Item, Item ID, Delete, Link) and the Drawings glossary; the Books glossary arrives with the copied core.
- Bundle ID changed with the rename, so Apple devices start with empty containers; no migration code is needed there.
- Suggested delivery order: process; crates (`penta-base`, rename, glossary and ADR moves); Item IDs for Drawings; Context folders and the Sync engine with Delete winning; Apple shell; web shell; copying the Books core; Books storage; Books Sync; Books client on Apple. The Sync engine change and the Books copy are the riskiest: land each alone with the existing tests green before and after.
