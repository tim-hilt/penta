# Cloud Backing: one list of Sync folders

Status: ready-for-agent
**ADRs:** ADR-0014, ADR-0016, ADR-0020, ADR-0023, ADR-0034

## Problem Statement

Each client and each binding writes out by hand which folders Cloud Backing Syncs. The native bindings open a Sync state, a cloud folder and a merge hook per folder, one block each, in `CloudSync::start_contexts`. The wasm bindings have one `WebDavProtocol` and one `SyncRun` constructor per folder. The web app's Core interface declares and implements each one. The web app's Cloud Backing keeps a file folder, a Sync state and an `.incoming` flag per folder, builds one protocol per folder from the same credentials, and lists them in a hand-ordered plan that is 217 lines long. The native observer has a callback per Context.

So adding a Context (Themes was the latest) takes edits in about six files and two languages. The copies have already drifted. Natively, Highlight Colors changes are reported to Books and Book changes are reported. In the web app, neither is reported, and nobody tells Bookmarks when Highlight Colors change, although Bookmarks shows them too (ADR-0034). A user whose Highlight Colors Sync in from another Device can end up looking at stale colours in the Article reader.

## Solution

The cloud crate owns one ordered list of Sync folders. Each entry says, once:

- which cloud folder it Syncs
- where its files sit locally
- where its Sync state is kept
- how it merges
- which Context hears about its changes

Both bindings and both runners go over that list instead of naming the folders. A client gives one local root, one state root and its credentials or storage, and gets every Sync folder. Adding a Context becomes one entry in the list plus the Context's own merge hook.

The user sees no change, except that every client now tells the same Contexts about the same changes.

## User Stories

1. As a developer, I want to add a Sync folder by adding one entry to one list, so that a new Context can't be half-wired.
2. As a developer, I want the order Sync folders run in to be decided once, so that "the files before their state" holds on every client.
3. As a developer, I want the cloud folder, local folder, state folder and merge hook of a Sync folder named together, so that I can read what a folder does in one place.
4. As a developer, I want the native bindings to build their Sync folders from the list, so that `start_contexts` stops growing with every Context.
5. As a developer, I want the wasm bindings to offer one way to get every folder's protocol and step for given credentials and time, so that the Core interface stops growing by two methods per Context.
6. As a developer, I want the web app's Cloud Backing to loop over the folders the core hands it, so that it holds no per-Context fields.
7. As a developer, I want the "is the server ready" check on Connect to cover every cloud folder from the same list, so that a new Context's folder is checked without extra code.
8. As a developer, I want the folders that share a cloud folder (Books and their state, Bookmarks and their state) to share it through the list, so that their `.incoming` knowledge and storage are shared correctly without hand pairing.
9. As a developer, I want the native observer told about changes per Context, through one callback, so that a new Context doesn't add a callback to the foreign trait.
10. As a developer, I want the mapping from Sync folder to the Context that hears about it decided in the list, so that native and web can't disagree.
11. As a user of the web app, I want my Bookmarks' Highlight Colors to update when they change on another Device, so that what I see matches my other Devices.
12. As a user of the Apple apps, I want my Bookmarks' Highlight Colors to update when they change on another Device, so that the Article reader shows the right colours.
13. As a user, I want Sync to keep Syncing every folder it Syncs today, in the same cloud folders, so that nothing I have in the cloud is lost or moved.
14. As a user, I want my existing Sync state kept, so that the first Sync after this change doesn't download or upload everything again.
15. As a user, I want progress to keep counting across all folders together, so that the bar still behaves as before (ADR-0020).
16. As a user, I want a failure in one folder to still stop or report the same way, so that the status I see doesn't change meaning.
17. As a user, I want Disconnect to forget every folder's Sync state, as today, so that reconnecting starts clean.
18. As a developer, I want the hidden local folders (Book and Bookmark state, Tags, Colors, Filters, Themes) created from the list, so that no client forgets to create one.
19. As a developer, I want Reconnect to hand the loop one storage per folder from the same list, so that starting and Reconnecting can't disagree on the order.
20. As a developer, I want a test that fails if a Sync folder is missing from either client, so that the clients can't silently drop a Context.

## Implementation Decisions

- **The list lives in the cloud crate**, which already depends on every Context crate for their merge hooks. It is an ordered, immutable description: for each Sync folder, its cloud folder name, its local path relative to the local root, its Sync state folder name, its merge hook and the Context told of its changes.
- **Today's order and names stay the same:**
  - Drawings
  - Books, then Book state
  - Bookmarks, then Bookmark state
  - Tasks
  - Notes
  - Tags
  - Colors
  - Filters
  - Themes

  State folder names stay as they are (`BooksState`, `BookmarksState`, the rest by their Context folder), so existing Sync state stays valid.
- **One local root per client.** Natively, the five Context folders already sit in Documents, and the hidden folders sit beside them or inside them as `.state`. The web app's OPFS uses the same relative paths. The native `SyncDirectories` shrinks to a local root and a state root. Tests that need separate folders use a temporary root.
- **The Context told of changes is a small enum, one value per list the clients refresh:**
  - Drawings
  - Books
  - Bookmarks
  - Tasks
  - Notes
  - Themes

  A folder can tell more than one Context. Colors tells Books and Bookmarks. Tags and Filters tell Tasks.
- **Native bindings:** `start_contexts` and `ContextStorages` become a loop over the list. Storages are opened per distinct cloud folder and shared by the folders that name it. The foreign `SyncObserver`'s per-Context `*_changed` callbacks become one `changed(context, names)` callback. Progress and status are unchanged.
- **Wasm bindings:** the per-Context `WebDavProtocol::new_for_*` and `SyncRun::new_for_*` constructors give way to one call. Given the credentials and the time, it returns the Sync folders, each with its protocol, its step, its local path, its state name and the Contexts it tells. `.incoming` knowledge is kept per cloud folder.
- **Web app:** Cloud Backing keeps its file folders, Sync states and `.incoming` flags in maps keyed by what the core returns. `runStep` and the Connect check become loops. The Drawings folder keeps using the Drawing store as its files, its one special case. That stays in the client because only the client knows that store.
- **No change to the step machine, the Sync loop, merge hooks or on-disk formats.**

## Testing Decisions

- Test through the highest seams that exist. Assert what Sync does (files arriving in the right local folder, the right Context being told), never how the list is built.
- **Cloud crate:** one test over the list:
  - every Context folder known today is present, in today's order
  - state names are unique, except where two folders deliberately share a cloud folder
  - every cloud folder appears in the Connect check

  Prior art: the Sync engine tests under the cloud crate's sync tests.
- **Native bindings / Apple:** the existing `CloudBackingTests` keep passing unchanged in behaviour. Add one test that a changed Highlight Colors file tells both Books and Bookmarks.
- **Web app:** the existing `CloudBacking*.test.ts` suites (Books, Bookmarks, Notes, Tasks, Themes, Sync, Status) are the guard and keep passing. Add a test that a Colors change reaches Bookmarks. Prior art: `CloudBackingThemes.test.ts`, the most recent Context added.
- Run the rclone-backed Sync tests once at the end, because ADR-0016 names them as the guard for the native engine's behaviour.

## Out of Scope

- Generating the uniffi and wasm wrappers from one source (the broader ADR-0014 cost).
- Splitting the rest of the native bindings' root module (cloud sign-in, drawing helpers).
- Any change to which folders Sync, how they merge, or where they sit in the cloud.
- Moving existing users' local folders. The relative paths are today's.

## Further Notes

- Found by `cq`: `CloudBacking.runStep` (217 lines) and `CloudSync::start_contexts` (148 lines) sit in the top hotspots, and `crates/web/src/lib.rs` ↔ `web/src/core/Core.ts` change together 74% of the time.
- The divergence in the Problem Statement (Books and Colors changes not reported by the web app) was found while reading the two runners side by side. The web app has no Books view, so telling Books there is harmless.
