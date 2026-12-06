# A Disk File is a second copy of a Drawing, kept in step on one Device

Builds on ADR-0003, ADR-0011, ADR-0019 and ADR-0020. Amended by ADR-0041: new Disk Files are Image Files (`.excalidraw.png`).

A Drawing can be Opened from, or Saved As, a `.excalidraw` file outside the app (a Disk File), e.g. in a project's repository. The Drawing stays an ordinary Drawing in the Context folder (OPFS on the web, Documents on Apple), which remains the source of truth for Cloud Backing, Item IDs and Links; the Disk File is a second copy the Device keeps in step with it. The tie (the granted file, the state at the last exchange) is kept per Device, outside the Drawing's file and outside the cloud. The two copies are exchanged when the Drawing autosaves, is opened, or the app comes to the front, and merged per Element against the last exchanged state, with the merge of ADR-0011, in a pure function in the core that both clients call.

## Considered Options

- **The Gallery entry points at the Disk File, which is the only copy**: no second copy, but Cloud Backing, Item IDs and listing would need a second kind of Drawing, and a lapsed permission or a moved folder would make the Drawing unreachable.
- **The tie Synced with the Drawing**: a path or grant is meaningless on another Device, and every Device would fight over a file only one of them can reach.
- **Disk wins, or app wins**: simpler, but an edit made with `git pull` or another editor while the app had unsaved changes would be lost.
- **Live file watching**: not available in the browser (Chrome's observer is experimental); checking on open and on coming to the front covers the usual `git pull`, then back to the app.

## Consequences

- Web: Chromium only (File System Access), the file handle kept in IndexedDB; Safari and Firefox offer Import and Save a Copy only.
- Apple: the grant is a security-scoped bookmark, like the iCloud Drive folder; the apps register as an editor (not the default) for `.excalidraw`.
- The Disk File gets the Drawing's Item ID once, and the app's own file format; a project's file changes only when its Scene does.
- The state at the last exchange is stored per tie, doubling the space of a tied Drawing on that Device.
- A Delete, or Stop Saving to File, never touches the Disk File; a Disk File gone from disk ends the tie and keeps the Drawing.
- A file in the app's own `Drawings` folder is simply that Drawing; one in the Cloud Provider's folder is Imported, never tied, so it never races Cloud Backing.
