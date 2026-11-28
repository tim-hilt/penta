# Cloud Backing in the web app (WebDAV)

Status: ready-for-agent
**ADRs:** ADR-0016, ADR-0011, ADR-0012, ADR-0014, ADR-0003, ADR-0009

## Problem Statement

The native app keeps a user's Drawings on their own WebDAV server through Cloud Backing, so every Apple Device shares them. The web app, the one place to draw on a Windows or Linux laptop, an Android tablet or a managed work computer, keeps its Drawings only in the browser. A Drawing started in the web app has to be downloaded and opened elsewhere by hand to continue it on the iPad, a Drawing from the iPad can't be continued in the browser without the same detour, and two copies edited apart can't be brought together again. Clearing the site's data loses every Drawing of that Device.

## Solution

The web app gets Cloud Backing with WebDAV, the Cloud Provider a self-hoster already runs for the native app (and for Leaf): the same server, the same `ExcalidrawNative` folder, the same plain `.excalidraw` files and the same per-Element merge, so the web app is one more Device among the user's Devices. In Settings the user Connects with the server URL, username and password; the Drawings then Sync on their own while the tab is shown, exactly by the native app's rules, because the web app runs the same Sync code compiled to WebAssembly (ADR-0016). The server must allow the web app's site to call it (CORS); for rclone that is one flag, documented in the self-hosting guide.

## User Stories

### Connecting

1. As a web app user, I want a Cloud Backing section in Settings (the Gallery's gear), so that I find it where the native app has it.
2. As a self-hoster, I want to Connect my WebDAV server with its URL, a username and a password, so that my browser's Drawings reach the server my other Devices use.
3. As a self-hoster, I want an `http://` URL refused with the native app's explanation, so that my password never travels in plain text.
4. As a self-hoster, I want to be told whether the server rejects my username or password or is not a WebDAV server, worded as in the native app, so that I know what to fix.
5. As a self-hoster whose server doesn't allow the web app's site, I want the failure message to name that possibility next to an unreachable server or an untrusted certificate, so that I think of the CORS setting.
6. As a self-hoster, I want the web app to use the `ExcalidrawNative` folder under my URL, as the native app does, so that all my Devices share the same Drawings and the server stays shared with other apps (Leaf).
7. As a user, I want the Connected section to show WebDAV and the server, so that I can see where my Drawings go.
8. As a user, I want the browser to remember the connection across visits, so that I don't type my password every time I open the web app.
9. As a user, I want the browser's own password prompt never to appear, so that the app alone asks for credentials.

### First Connect

10. As a user Connecting a browser that already has Drawings, I want them merged with the ones on the server, so that nothing on either side is lost.
11. As a user Connecting a new browser, I want every Drawing on the server to appear in the Gallery, so that I can continue there what I began on the iPad.
12. As a user, I want two Drawings of the same name that share Elements (or are both empty) merged into one, and unrelated ones both kept with the browser's one renamed ("Sketch 2"), exactly as on the native app, so that Connecting a browser never duplicates or mixes up my work.

### Everyday Sync

13. As a user, I want a Drawing I change in the browser to reach the server a few seconds after I stop, so that my other Devices see it.
14. As a user, I want changes from my other Devices to show up within about 10 seconds while the web app's tab is shown, and at once when I open the web app or come back to its tab, so that I always see the latest Drawings.
15. As a user, I want Drawings I create, rename, duplicate, import or delete in the web app's Gallery to be Synced like the native app's, so that the Gallery looks the same everywhere.
16. As a user, I want nothing to Sync while the tab is hidden, so that a forgotten tab costs no battery or data.
17. As a user who works offline, I want my changes kept and Synced once the browser is online again, so that being offline costs nothing.
18. As a user, I want only changed Drawings transferred and an idle poll to cost one listing, so that Sync is quick and cheap on a phone's data plan.
19. As a user, I want the Gallery to show "Syncing 3 of 40 Drawings" while Drawings transfer, so that I know when a new browser has everything.
20. As a user, I want Settings to show the status (Not synced yet, Up to date, Syncing, Offline, Access lost, Full) and the time of the last Sync, so that I can tell it works.
21. As a user, I want the Gallery's thumbnails and order to follow Synced changes, so that it shows what the Drawings now look like.

### Concurrent changes

22. As a user who edits a Drawing in the browser and on the iPad while apart, I want both sets of changes merged Element by Element, as between native Devices, so that I never choose one and lose the other.
23. As a user, I want erases, images, stacking order and the background colour or grid to merge as they do between native Devices, so that the web app is not a weaker Device.
24. As a user who deletes a Drawing in one place while it is edited in another, I want the edit to win, so that work is never lost to a delete.
25. As a user, I want a write lost to another Device's overwrite on the server repaired on the next Sync, so that a race never loses changes.

### The open Drawing

26. As a user with a Drawing open in the web app, I want changes from my other Devices to appear in it live, so that I don't have to leave it and open it again.
27. As a user, I want undo to undo only my own changes, never Synced ones, so that undo stays predictable.
28. As a user drawing, dragging or typing when a change to that Element arrives, I want my version kept until I let go or commit, so that Sync never yanks an Element from under my finger.
29. As a user, I want my Selection, open Text view and viewport kept when changes arrive, so that I am not interrupted.
30. As a user with a Drawing open that another Device deletes, I want it kept open, and kept if I keep editing it, so that my edit wins.
31. As a user with a Drawing open that another Device renames, I want it to follow the new name if I haven't changed it, so that I keep working on the same Drawing.

### Several tabs

32. As a user with the web app open in two tabs, I want only one of them to Sync at a time, so that the tabs don't transfer the same Drawings twice or write over each other.
33. As a user with two tabs, I want a change one tab Synced to show in the other tab's Gallery and open Drawing, so that both tabs show the same Drawings.
34. As a user, I want Connecting or Disconnecting in one tab to apply to the other tabs, so that a tab never Syncs with forgotten credentials.

### Problems

35. As a user whose WebDAV password changed, I want Settings to show "Access lost" with a password field and Reconnect, and the Gallery a warning icon, so that I notice and can fix it.
36. As a user, I want Reconnect to resume Sync where it stopped, so that I don't set Cloud Backing up again.
37. As a user whose server is full, I want Settings and the Gallery to say so, downloads to go on and the warning to clear by itself once there is space, so that I know why my Drawings stop uploading.
38. As a user, I want a Drawing that can't be read left alone on both sides, so that a damaged file can still be recovered.
39. As a user who closes the tab or loses the connection in the middle of a Sync, I want no half-written Drawing anywhere and the next Sync to start over, so that an interruption never damages a Drawing.

### Disconnecting

40. As a user, I want Disconnect to stop Cloud Backing in this browser, forget the credentials and keep every Drawing, so that disconnecting never loses work.
41. As a user who Connects again after a Disconnect, I want my Drawings merged without duplicates, so that reconnecting is safe.
42. As a user, I accept that a Drawing deleted in the browser while Disconnected comes back on the next Connect, as on the native app.
43. As a user, I accept that the credentials are kept in the site's storage of this browser, beside the Drawings, since browsers have no keychain, and that clearing the site's data removes both.

### Self-hosting

44. As a self-hoster running rclone for the native app and Leaf, I want the self-hosting guide to tell me the one flag (`--allow-origin`) that lets the web app use the same server, so that I add it to my existing service.
45. As a self-hoster, I want the guide to tell me how to check that my rclone supports the flag and that my tunnel passes the browser's preflight, so that I can tell a CORS problem from a network one.
46. As a self-hoster, I want the guide to say which servers can't be used from the web app (those that can't allow an origin, such as stock Nextcloud), so that I don't waste time on them.

### Native app and size

47. As a native app user, I want Sync to behave exactly as before after its code is shared with the web app, so that the web app costs me nothing.
48. As a web app user, I want Cloud Backing to add little to the web app's download, so that it still loads quickly; the growth is measured and recorded.

### Developer

49. As a developer, I want the Sync rules to exist once, in Rust, for every client, so that a fix to them reaches the native app and the web app together.
50. As a developer, I want the web app's Cloud Backing tested in `make check` on Node against an in-memory WebDAV server, so that it needs no network or rclone.

## Implementation Decisions

### Sync logic without I/O in the cloud crate (ADR-0016)

- **The Sync engine becomes a step machine.** A Sync step is an object that, given the Device's view of its Drawings, yields one request at a time and is handed its result: list the cloud folder; list the local Drawings with their stamps; read a local Drawing; read or write Sync state for a name (the last-Synced bytes, the cloud marker, the stamp) or forget it; download a blob; upload bytes as a blob; delete a blob; write a local Drawing only if it still holds the expected bytes (none expected: only if absent); rename a local Drawing only if it still holds the expected bytes; delete a local Drawing only if it still holds the expected bytes. A guarded write, rename or delete reports whether it happened. When the step is done it yields the outcome: the names it changed locally (a rename as the old and the new name), an error if any, whether access was lost, whether the storage is full. Progress ("N of M") is part of what it reports between requests. Cancelling is the caller simply not continuing; the step leaves nothing half-done because every write it requests is whole.
- **Every rule of today's engine moves into the step machine unchanged**: deciding per name from local bytes, cloud marker and last-Synced state; merging with base; uploading onto the base; first meeting with the sameness test and the next free name; edit winning over delete; skipping unparseable files; healing overwritten uploads; idle polls costing one listing and a scan of stamps; trusting a stamp only after it has settled.
- **The stamp is opaque to the engine**: a string the client supplies per local Drawing, together with its modification time so the engine can tell whether it has settled. The native client's stamp is inode, modification time and size; the web app's is modification time and size.
- **Sync state is reached through the step's requests**, not a folder, so each client keeps it where it keeps private data: the native app in its state folder as today (same layout, so existing Devices keep their history), the web app in a private folder of its storage that the Drawing store never lists.
- **The Sync loop's schedule and status** (debounce, poll, backoff, offline, blocked until Reconnect, in front or not, the status after a step) are already pure; they are made public to clients that drive time themselves. The native loop keeps its thread and drives the same schedule.
- **The WebDAV storage splits into protocol and sending.** The protocol says which request to send for connect (checking https, then the folder's existence and creating it), list, get, put (to `.incoming`, then `MOVE`, creating `.incoming` when missing), and delete, with method, URL, headers and body; and turns each answer (status, body) into the result or the error the storage reports: rejected credentials as access lost, no space as full, an unexpected answer as an error, a listing parsed with the existing PROPFIND reader into blobs with markers. The native WebDAV storage becomes protocol plus ureq; its rclone tests stay.
- **A `native` feature**, on by default, holds ureq, TLS, `libc`, the native runners, directory storage, iCloud Drive, Google Drive and OneDrive. Without it the crate builds for `wasm32-unknown-unknown` and holds only the step machine, the schedule and status, and the WebDAV protocol.
- **Native behaviour is unchanged**: the blocking `sync_step` and `SyncLoop` keep their signatures and become runners that answer the step machine's requests with file access and the storage; the bindings and the Swift client don't change.

### Web bindings

- The web bindings depend on the cloud crate without `native` (ADR-0014 amended) and expose, hand-written as before: the Sync step (start from the listings, next request, hand back a result, outcome, progress), the schedule (events in, next due time and status out), the WebDAV protocol (request for an operation, interpretation of an answer, connect checks with typed failures), and the Editor's existing "merge Synced bytes" operation. Requests and results cross as small objects with a kind and plain fields (strings, byte arrays, booleans); no serialisation format is added.

### The web app's Cloud Backing module

- **One module is the seam of the web app's Cloud Backing**: Connect (URL, username, password) with typed failures, Disconnect, Reconnect (password), "a Drawing changed here", "the tab was shown or hidden", "online or offline", and listeners for status, progress, last Sync time and the names a step changed locally. It runs the step machine against the Drawing storage and a WebDAV sender, and the schedule against timers.
- **The WebDAV sender** is `fetch`, passed in so tests can replace it: it sends what the protocol asks, with `Authorization: Basic` on every request (never relying on a challenge, so the browser's own prompt never appears), and hands status and body back. A `fetch` that throws (network, certificate or CORS) is reported as unreachable or offline.
- **Local Drawings** are the Drawing store's files; the module requests writes through the same storage the store uses and in the same order of writes as the open Drawing, so an autosave and a Sync write never interleave inside one file. The Drawing store's listing ignores the Sync state folder.
- **Credentials and the Connected state** (provider, URL, username, password) are kept in the site's storage (IndexedDB or OPFS), read at start to resume Sync, and removed with the Sync state on Disconnect.
- **Several tabs**: a step runs only while its tab holds a Web Lock for Sync, so steps of different tabs never overlap. A tab that changed Drawings, Connected or Disconnected tells the others over a BroadcastChannel; they relist the Gallery, merge into their open Drawing and start or stop their loop.
- **The open Drawing** gets the native app's behaviour: when a step rewrote its file, the bytes go to the Editor's "merge Synced bytes" instead of reopening; when a step renamed it, it follows the new name; when a step deleted it, it stays open and its next save writes it again.
- **"In front"** is the tab being visible; online is the browser's online state and events.

### Chrome

- **Settings** gains a Cloud Backing section above Appearance: while Disconnected, the WebDAV form (Server URL with the `https://example.com/dav` hint, Username, Password, Connect) and the failure message; while Connected, WebDAV and the server, Status, Last Sync, Disconnect, and while access is lost a password field with Reconnect. Wording follows the native app's (`ConnectError` messages, status texts); the unreachable message adds "or the server doesn't allow this site (CORS)". No provider picker: WebDAV is the only Cloud Provider of the web app.
- **The Gallery** shows "Syncing N of M Drawings" while Drawings transfer and a warning icon while Sync is blocked (access lost, full), and relists and refreshes the thumbnails of the Drawings a step reports.

### Documentation

- The self-hosting guide gains a web app section: add `--allow-origin https://<web app host>` to the rclone service (one origin per server; Leaf, the native app and the web app share it), check that the installed rclone knows the flag, check the preflight through the tunnel with `curl -X OPTIONS` and an `Origin` header, and the servers that can't be used from the web app. The Connect failure list gets the CORS cause.
- The web app spec's Out of Scope loses Cloud Backing (WebDAV); the wasm size before and after is recorded in ADR-0016's consequences.

## Testing Decisions

- Tests check behaviour seen from outside: the bytes of Drawings on each Device and on the server, what the module reports (status, progress, changed names, failures), and the Scene of the open Drawing. They don't check the sequence of a step's requests or how Sync state is stored, except where the request count is the requirement (one listing per idle poll). Written test-first.
- **Seam 1, existing: the cloud crate's tests.** The multi-Device Sync integration tests over a shared directory storage, the Sync loop's tests with a fake clock, the problems tests and the WebDAV tests against `rclone serve webdav` must pass unchanged while the engine moves onto the step machine and the WebDAV storage onto the protocol. They are the guard that native behaviour does not change. A build of the crate without `native` for `wasm32-unknown-unknown` is part of the wasm build in `make check`.
- **Seam 2, new: the web app's Cloud Backing module in Vitest on Node with the real wasm.** Each test sets up two or three Devices, each a Drawing store on in-memory storage with its own Cloud Backing module, all talking through a replaced `fetch` to one in-memory WebDAV server (PROPFIND, GET, PUT, MKCOL, MOVE, DELETE, ETags, Basic auth, and switches for rejecting credentials, answering 507, failing the network). Cases: Connect failures (http URL, wrong credentials, not WebDAV, unreachable); one-sided create, edit, rename, delete in both directions; Element-level merge of concurrent edits; first Connect with same and unrelated same-named Drawings; edit wins over delete; a lost write healed; idle polls costing one listing and no transfer; progress and status, including access lost with Reconnect and full storage still downloading; Disconnect forgetting credentials and state but keeping Drawings, and Connecting again without duplicates; the schedule with fake timers (debounce, poll while shown, nothing while hidden or offline, at once on coming back); steps of two modules on one storage never overlapping. Prior art: `crates/cloud/tests/integration/sync.rs` and `problems.rs` for the cases, `DrawingStore.test.ts`, `Gallery.test.ts` and `OpenDrawing.test.ts` for the style.
- **Seam 3, existing: the bindings in `Core.test.ts`**: merging Synced bytes into an Editor shows the remote Element and adds no undo step. The Editor behaviour itself is covered by the core's integration tests.
- No test against a real WebDAV server from the web app in `make check` or the browser tests; the protocol is covered by the Rust rclone tests, and the CORS path is checked by hand against the self-hosted server.

## Out of Scope

- Google Drive, OneDrive and iCloud Drive in the web app (OAuth redirects, CORS of their APIs, no iCloud Drive in browsers).
- A server-side proxy or the web app's own server to avoid CORS; servers that can't allow an origin.
- Encrypting the stored credentials, or asking for the password per session.
- Sync while the tab is hidden, in a service worker, or with Background Sync.
- Real-time collaboration, presence or other Devices' cursors.
- Changes to the native app's Sync behaviour, its bindings or its Swift client.
- Everything the native Cloud Backing spec leaves out (version history, a conflict UI, folders, keeping identity across renames).

## Further Notes

- The self-hoster's server is the rclone service already running for Leaf behind a Cloudflare Tunnel; rclone answers the CORS preflight without authentication once `--allow-origin` is set (verified locally with rclone 1.75: `Access-Control-Allow-Methods` lists PROPFIND, MKCOL, MOVE; `Access-Control-Allow-Headers` lists Authorization, Depth, Destination, Overwrite). rclone takes one origin, so local development uses a second rclone allowing `http://localhost:3000`.
- Delivery order: the `native` feature split; the step machine with native running on it; the WebDAV protocol split; the web bindings; the web module with Connect and one-sided Sync; merges, first Connect and deletes; the open Drawing and several tabs; status, problems and the chrome; documentation and the size measurement. Each becomes its own issue under `.scratch/web-cloud-backing/issues/`.
- The step machine is the riskiest change: it rewrites a working engine; land it alone, with the existing tests green before and after.
