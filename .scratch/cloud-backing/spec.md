# Cloud Backing

Status: ready-for-agent
**ADRs:** ADR-0011, ADR-0012, ADR-0003, ADR-0009, ADR-0001, ADR-0007

## Problem Statement

Drawings live only on the Device they were made on. A user who sketches on an iPhone, keeps working on an iPad and presents from a Mac has to move files by hand through Files or Finder, and two copies edited apart can't be brought back together. Excalidraw's own answer, excalidraw.com with an account or a collaboration room, needs a browser, which is the thing this app exists to avoid on touch devices. Users also want to choose where their Drawings live: some self-host a WebDAV server, others use iCloud Drive, Google Drive or OneDrive.

## Solution

**Cloud Backing** keeps the Drawings in the user's own cloud storage as well, so all their Devices share them. In a new Settings screen the user Connects one **Cloud Provider**: WebDAV (server URL, username, password; https only), iCloud Drive, Google Drive or OneDrive (a single "Connect" button each). The Drawings then Sync on their own: on launch, when the app comes to the front, a few seconds after a change, and every 10 seconds while it is in front. There is no server of the app's own.

In the cloud, the Drawings are plain `.excalidraw` files in an `ExcalidrawNative` folder that excalidraw.com and other tools can open and edit. When the same Drawing changes on two Devices, or on a Device and in the cloud folder, the changes are merged Element by Element the way Excalidraw's collaboration does, so nothing either side did is lost. An open Drawing takes in changes from other Devices live, without them becoming undo steps. Disconnect forgets the credentials and keeps every Drawing on the Device; Connecting again just merges.

## User Stories

### Connecting

1. As a user, I want to open a Settings screen with ⌘, on the Mac, so that I find Cloud Backing where Mac apps keep their settings.
2. As an iPhone or iPad user, I want a gear button in the Gallery that opens Settings, so that I can reach Cloud Backing without opening a Drawing.
3. As a user, I want to pick a Cloud Provider from a list showing each one's icon, so that I recognise the service I use.
4. As a self-hoster, I want to Connect a WebDAV server with its URL, a username and a password, so that my Drawings stay on hardware I own.
5. As a self-hoster, I want an `http://` URL refused with an explanation, so that my password never travels in plain text.
6. As a self-hoster, I want a server whose certificate comes from my own CA to work once my Device trusts that CA, so that I don't need a public certificate.
7. As a self-hoster, I want to be told whether the server is unreachable, rejects my username or password, or is not a WebDAV server, so that I know what to fix.
8. As a self-hoster, I want the app to keep everything in an `ExcalidrawNative` folder under my URL, so that the server can be shared with other apps.
9. As an iCloud Drive user, I want one "Connect" button that asks me once to grant iCloud Drive, so that I don't have to find a folder myself.
10. As an iCloud Drive user, I want to be told to turn on iCloud Drive in the system Settings when it is off, so that I know why Connecting failed.
11. As an iCloud Drive user, I want granting any other folder than iCloud Drive itself to be refused with an explanation, so that my Drawings always end up in `iCloud Drive/ExcalidrawNative`.
12. As a Google Drive user, I want "Connect" to open Google's sign-in page, so that I never give my password to the app.
13. As a Google Drive user, I want the app to see only the files it created, so that it can't read the rest of my Drive.
14. As a OneDrive user, I want "Connect" to open Microsoft's sign-in page and the Drawings to go into `Apps/ExcalidrawNative`, so that the app is confined to its own folder.
15. As a OneDrive user with a work or school account, I want to be told that such accounts are not supported, so that I am not left wondering why Connecting failed.
16. As a user, I want cancelling a sign-in page or a folder prompt to do nothing at all, so that backing out is not treated as an error.
17. As a user, I want the Connected row to show the Cloud Provider's icon and the account (Google Drive, OneDrive), server (WebDAV) or folder (iCloud Drive), so that I can see where my Drawings go.
18. As a user, I want only one Cloud Provider Connected at a time, and switching to another to Disconnect the current one after a confirmation, so that my Drawings don't end up split between services.
19. As a user, I want my credentials kept in the system's keychain, so that they are as safe as my other passwords.

### First Connect

20. As a user Connecting a Device that already has Drawings, I want them merged with the ones in the cloud, so that nothing on either side is lost.
21. As a user Connecting a new Device, I want every Drawing in the cloud to appear in the Gallery, so that I can carry on where I left off.
22. As a user, I want two Drawings of the same name that are really the same Drawing (they share Elements) merged into one, so that Connecting again after a Disconnect, or switching Cloud Provider, doesn't duplicate my work.
23. As a user, I want two unrelated Drawings that happen to have the same name both kept, the one on this Device renamed to the next free name ("Sketch 2"), so that neither is mixed into the other.
24. As a user, I want two empty Drawings of the same name treated as one, so that I don't get pointless "Untitled 2" copies.

### Everyday Sync

25. As a user, I want a Drawing I change to reach my other Devices a few seconds after I stop, so that I can switch Devices without thinking about it.
26. As a user, I want changes from my other Devices to show up within about 10 seconds while the app is in front, and at once when I launch it or bring it to the front, so that I always see the latest Drawings.
27. As a user, I want a Drawing I create on one Device to appear in the Gallery of the others, so that new work is shared too.
28. As a user, I want a Drawing I rename on one Device to have the new name on the others, so that the Gallery looks the same everywhere.
29. As a user, I want a Drawing I delete on one Device to be deleted on the others, so that I clean up only once.
30. As a user, I want a Drawing I duplicate to be Synced like any new Drawing, so that the copy is on every Device.
31. As a user, I want the Gallery's thumbnails and order (last modified first) to reflect Synced changes, so that the Gallery shows what the Drawings now look like.
32. As a user who works offline, I want my changes kept and Synced as soon as I am online again, so that being offline costs nothing.
33. As a user with a slow or metered connection, I want only changed Drawings to be downloaded or uploaded, so that Sync is quick and cheap.
34. As a user, I want the Gallery to show "Syncing 3 of 40 Drawings" while Drawings transfer, so that I know when a new Device has everything.
35. As a user, I want Settings to show the status of Cloud Backing (up to date, Syncing, offline, the time of the last Sync), so that I can tell it is working.

### Concurrent changes

36. As a user who edits a Drawing on two Devices while they are apart, I want both sets of changes merged, so that I don't have to choose one and lose the other.
37. As a user who moves an Element on one Device and recolours another on a second, I want both changes in the merged Drawing, so that unrelated edits never conflict.
38. As a user who changes the same Element on two Devices, I want the more-edited version (Excalidraw's `version`, ties broken as Excalidraw does) to win everywhere, so that every Device settles on the same Drawing.
39. As a user who erases an Element on one Device while another Device edits other Elements, I want the erase and the edits both kept, so that erasing merges like any other change.
40. As a user who adds an image on one Device and another on a second, I want both images kept, so that no attached file is lost.
41. As a user, I want the stacking order of Elements merged as Excalidraw orders them (by their fractional index), so that the merged Drawing layers the same everywhere.
42. As a user who deletes a Drawing on one Device while another Device edits it, I want the edit to win and the Drawing to come back everywhere, so that work is never lost to a delete.
43. As a user who renames a Drawing on one Device while another edits it under the old name, I want both kept (the renamed one and the edited one under the old name), so that the edit is not lost.
44. As a user, I want a write by one Device that another Device overwrites in the cloud to be repaired on the next Sync, so that a race between Devices never loses changes.
45. As a user, I want the background colour or grid that excalidraw.com stores with a Drawing kept when another Device Syncs, so that a Device that never touched them doesn't undo them.

### The open Drawing

46. As a user with a Drawing open, I want changes from another Device to appear in it live, so that I don't have to close and reopen it.
47. As a user, I want undo to undo only my own changes, never ones Synced from another Device, so that undo stays predictable.
48. As a user dragging, drawing or typing into an Element when a change to it arrives, I want my version kept until I let go or commit, so that Sync never yanks an Element out from under my finger.
49. As a user, I want my Selection, open Text view and viewport kept when changes arrive, so that I am not interrupted.
50. As a user with a Drawing open that another Device deletes, I want it kept open, and kept, if I keep editing it, so that my edit wins as it does everywhere else.
51. As a user with a Drawing open that another Device renames, I want it to follow the new name if I haven't changed it, so that I keep working on the same Drawing.

### Changes from outside the app

52. As a user who edits a Drawing's file in the cloud folder with excalidraw.com or another tool, I want those edits merged into my Devices, so that I can use other tools on the same Drawings.
53. As a user who puts an `.excalidraw` file into the cloud folder (WebDAV, iCloud Drive, OneDrive), I want it to appear as a Drawing on my Devices, so that I can bring Drawings in from elsewhere.
54. As a Google Drive user, I accept that files I put into the folder through the Drive website stay invisible to the app, since it may only see files it created.
55. As a user who adds, edits, renames or deletes a Drawing in Files or Finder, I want that Synced like a change made in the app, so that it doesn't matter where I made it.
56. As a user, I want Element types and properties the app doesn't know preserved through Sync, so that Drawings made with newer Excalidraw lose nothing.

### Problems

57. As a user whose sign-in was revoked or whose WebDAV password changed, I want Settings to show "Access lost" with a Reconnect button, and a warning icon in the Gallery, so that I notice and can fix it.
58. As a user, I want Reconnect to resume Sync where it stopped, so that I don't have to set Cloud Backing up again.
59. As a user whose cloud storage is full, I want Settings to say "<Cloud Provider> is full" and the Gallery to show the warning icon, cleared on its own once there is space, so that I know why Drawings stop uploading.
60. As a user, I want Sync to keep downloading other Devices' changes while my cloud is full, so that I still see them.
61. As a user, I want a Drawing's file that can't be read (broken JSON) left alone rather than overwritten or deleted, so that a damaged file can still be recovered.
62. As a user, I want an interrupted upload or download to start over on the next Sync without leaving a half-written Drawing anywhere, so that a lost connection never damages a Drawing.

### Disconnecting

63. As a user, I want Disconnect to stop Cloud Backing and keep every Drawing on this Device, so that disconnecting never loses work.
64. As a user, I want Disconnect to forget the credentials only on this Device, leaving my other Devices and the cloud as they are, so that I can disconnect one Device alone.
65. As a user who Connects again after a Disconnect, I want my Drawings merged with the cloud without duplicates, so that reconnecting is safe.
66. As a user, I accept that a Drawing deleted on this Device while Disconnected comes back from the cloud on the next Connect, since the Device no longer knows it was Synced.

### Lightweight

67. As a user, I want polling to cost one listing request when nothing changed, so that Cloud Backing doesn't drain my battery or data.
68. As a user, I want the app to stay small and fast with Cloud Backing added, so that the app keeps its reason for existing.

## Implementation Decisions

### Modules

- **Merge, in the core (pure, no I/O, no new dependencies, ADR-0009).** Given a Drawing's bytes at the last Sync (or none), the local bytes and the remote bytes, it returns the merged bytes. Elements are matched by id; the higher `version` wins, ties broken by `versionNonce` as Excalidraw's `reconcileElements` does; erased Elements stay as `isDeleted` tombstones and merge like any other version. The result is ordered by fractional index, as Excalidraw orders reconciled Elements, fixing indices that collide. The `files` map is the union by id. `appState` is merged key by key against the last-Synced bytes, the remote winning when both changed a key; with no last-Synced bytes, the remote wins. Every other top-level member is kept as in ADR-0003. The merge is deterministic and order-independent: merging in any order, any number of times, gives the same bytes.
- **Sameness test, in the core.** Decides whether two same-named Drawings are one Drawing: they are if they share at least one Element id, or both have no Elements; otherwise they are unrelated. Used whenever there is no last-Synced state for a name (first Connect, Connecting again, both Devices creating the same name offline).
- **Live merge into the open Scene, through the Editor.** The Editor gets a "merge Synced bytes" operation that applies the merge to its Scene without recording an undo step, keeps the Selection (minus Elements now deleted), the Text view and the viewport, and keeps the version of any Element in an unfinished interaction (drag, stroke, point edit, text being edited) until that interaction ends, after which the normal version rule applies. Exposed through the bindings like the other Editor operations (ADR-0007).
- **`crates/cloud` (new, ADR-0012).** Copied from Leaf and adapted:
  - The **storage interface** (put, get, list, delete). A listing returns, per blob, its name and something that changes when it is overwritten (ETag, or modified time and size), since Drawings, unlike Leaf's files, are overwritten.
  - **Directory storage**, used for iCloud Drive (and in tests as the stand-in cloud), with Leaf's handling of not-yet-downloaded `.name.icloud` placeholders: treated as absent while the client is asked to have them downloaded.
  - **WebDAV, Google Drive and OneDrive storages**, the OAuth sign-in and token refresh (the core of `crates/cloud` runs it; the client only presents the consent page and hands back the redirect, and is given rotated refresh tokens to store), and the shared HTTP client: ureq on the system's TLS on Apple platforms (as Leaf's ADR-0023), rustls elsewhere.
  - The **Sync engine**: given the Device's Drawings folder, a private folder for its Sync state and a storage, one Sync step lists both sides, works out per Drawing what changed since the last Sync, and downloads, merges, writes and uploads only those. It reads and writes the Drawings folder itself, atomically (whole old or whole new file), so the app's existing outside-change detection sees its writes.
  - The **Sync loop**: runs steps on start, on coming to the front, a few seconds after the last local change (debounced), and every 10 seconds in front; stops in the background; backs off while offline and retries; reports progress ("N of M Drawings") and status (up to date, Syncing, offline, access lost, full, last Sync time); can be cancelled.
- **Sync state (per Device, never Synced, never in the Documents folder).** For each Drawing name: its bytes at the last Sync (the merge base) and the cloud blob's change marker as last seen. Forgotten on Disconnect.
- **Bindings.** Expose Connect (per Cloud Provider, with typed failures: cancelled, access denied, wrong credentials, not https, not WebDAV, unreachable, iCloud Drive unavailable, wrong folder, unsupported account), Disconnect, Reconnect, the Sync loop's controls (start, foreground, background, local change happened) and its status and progress callbacks, and a callback naming the Drawings a Sync step changed, renamed or deleted locally.
- **Apple client.**
  - A new **Settings** screen holding only Cloud Backing: the standard Settings window on the Mac (⌘,), a sheet from a gear button in the Gallery on iPhone and iPad. Cloud Provider picker with each provider's icon, the WebDAV form, one "Connect" button for the others, the Connected row, status, Reconnect, Disconnect (with a confirmation when switching provider).
  - Credentials and refresh tokens in the keychain.
  - The OAuth consent page via the system's web authentication session; the iCloud Drive grant via a folder picker on iCloud Drive's root, kept as a security-scoped bookmark.
  - The Gallery shows "Syncing N of M Drawings" while Drawings transfer and a warning icon while Sync is blocked (access lost, full); it relists and refreshes thumbnails of the Drawings a Sync step reports.
  - The open Drawing: when Sync rewrites its file, the app hands the new bytes to the Editor's merge instead of reloading; when the file was renamed by Sync it follows the new name (as it already follows renames from Files and Finder).

### Cloud layout and identity

- The cloud folder is `ExcalidrawNative`: `<url>/ExcalidrawNative/` (WebDAV), `iCloud Drive/ExcalidrawNative`, `My Drive/ExcalidrawNative` (Google Drive, `drive.file` scope), `Apps/ExcalidrawNative` (OneDrive, `Files.ReadWrite.AppFolder`, app registration named "ExcalidrawNative").
- Each Drawing is `<name>.excalidraw` in it, byte-compatible with what the app writes locally. No other files are kept there.
- A Drawing is its file name. A rename reaches other Devices as a delete of the old name and an add of the new one.

### Sync rules per Drawing name

With L = local file, R = cloud file, B = last-Synced state (if any):

- Changed on one side only: copy it to the other.
- Changed on both: merge (base B) and write the result to both.
- No B (never Synced under this name): if L and R are the same Drawing by the sameness test, merge them without a base; otherwise keep both, renaming the local one to the next free name, and Sync both.
- Gone from one side, unchanged on the other since B: delete it on the other side (a delete reaches every Device).
- Gone from one side, changed on the other since B: put it back (an edit wins over a delete).
- A file that can't be parsed is skipped and left as it is on both sides.
- After a step, B is what both sides now hold. A Device whose write was overwritten in the cloud finds its newer Elements missing at the next step and writes the merge again.

### Cost

- A poll is one listing of the cloud folder plus a scan of the local folder's names and modification dates. A Drawing is downloaded only when its cloud change marker differs from the one last seen, and uploaded only when the local file changed since the last Sync.
- Whole files are transferred, images included.

## Testing Decisions

- Tests check behaviour that can be seen from outside: the bytes of Drawings in folders, Elements in the Scene, what the user sees. They never check how Sync state is stored or which requests are sent, except where request count is the requirement (one listing per idle poll).
- **Main seam: the Sync engine with several Devices and one stand-in cloud** (`crates/cloud` tests). Each test sets up two or three Devices, each with a temporary Drawings folder and Sync state folder, Syncing against one shared directory storage. Every Sync rule is a test here: one-sided changes; Element-level merges of concurrent edits; erases merging; image `files` united; `appState` kept; fractional-index order; edit wins over delete; rename crossing an edit leaving both; unrelated same-named Drawings becoming "Sketch 2"; related ones (shared Element ids, or both empty) merged; reconnecting after a Disconnect without duplicates; a lost write (one Device's upload overwritten by another's) healed on the next step; files edited, added or removed directly in either folder (standing in for Files, Finder and excalidraw.com); unparseable files left alone; unknown Element types and properties preserved; idle polls transferring nothing. Prior art: Leaf's Sync engine tests over a shared directory storage.
- **The Sync loop with a fake clock**, in the same crate: syncs at once on start and coming to the front; debounces a burst of local changes into one step; polls every 10 seconds; nothing runs offline and coming online Syncs; a failing step retries; full storage blocks uploads but keeps downloading and clears itself; lost access blocks until Reconnect; progress reported as Drawings done of total; dropping the loop cancels a running transfer. Prior art: Leaf's sync loop tests.
- **The Editor seam** (new module in the core's integration tests, `crates/core/tests/integration/`): merging Synced bytes into an open Scene shows the remote changes, adds no undo step (undo still undoes the user's last own change), keeps the Selection, the Text view and the viewport, and keeps an Element in an unfinished drag, stroke or text edit at its local version until the interaction ends. Prior art: the existing integration modules such as `undo_redo` and `text_editing`.
- **Cloud Provider storages** against stand-ins: WebDAV against a real `rclone serve webdav` over a 30-day self-signed certificate (skipped without rclone or openssl), covering https-only, wrong credentials, not WebDAV, unreachable and overwrite markers; Google Drive and OneDrive against a local fake HTTP server answering like their APIs, covering sign-in, token refresh and rotation, revoked access, full storage and unsupported accounts. iCloud Drive is the directory storage plus placeholder tests. Prior art: Leaf's WebDAV, Google Drive and OneDrive tests.
- **Swift**: `OutsideChangesTests` grows cases for a file rewritten or renamed by Sync while open (merged, not reloaded; follows the rename); `GalleryTests` for "Syncing N of M" and the warning icon; a new `CloudBackingTests` (prior art: Leaf's) for the Settings model's Connect, Disconnect, Reconnect, switching with confirmation and failure messages.
- `make check` runs the Rust tests; tests needing rclone or the network skip cleanly when it is absent.

## Out of Scope

- Syncing anything other than Drawings: viewports, thumbnails, the last Tool and style, settings stay per Device.
- Real-time collaboration, presence, cursors of other Devices, and Sync in the background or by push.
- Several Cloud Providers at once, or mirroring between them.
- A server of the app's own, CloudKit, or an iCloud container (no paid Apple Developer membership).
- OneDrive work and school accounts; the full Google Drive scope (files not created by the app).
- Keeping a Drawing's identity across renames (a hidden id in the file); a rename crossing an edit leaves two Drawings.
- Version history, a trash for deleted Drawings, or a conflict-resolution UI.
- Partial uploads or storing images apart from their Drawing.
- Folders or subfolders of Drawings.
- Android and Linux clients (the crate is ready for them; their UI is not part of this).
- Moving other options into the new Settings screen.

## Further Notes

- Delivery order: WebDAV first, establishing the merge, the Sync engine and loop, the Settings screen and the Gallery's status; then iCloud Drive, Google Drive and OneDrive, each reusing that groundwork. Each becomes its own issue under `.scratch/cloud-backing/issues/`.
- Steps only a human can do: a Google Cloud project with an OAuth client per platform, all in that one project (`drive.file` access is per project), published "In production" so refresh tokens don't expire after 7 days; an Azure app registration named "ExcalidrawNative" for personal accounts. Leaf's own projects should not be reused.
- Measure the release app's size before and after `crates/cloud`, as Leaf's ADR-0023 did, and record it.
- A self-hosting guide like Leaf's `docs/self-hosting.md` (rclone on a Raspberry Pi behind a Cloudflare Tunnel) should come with the WebDAV issue, pointing at the `ExcalidrawNative` folder.
- Excalidraw's own reconciliation (`reconcileElements` in the upstream source) is the reference for the version and tie-breaking rules and the index fixing; matching it keeps Drawings edited by excalidraw.com merging correctly.
