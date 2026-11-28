# 05: Web: Sync changes made on one side only (tracer bullet)

Spec: .scratch/web-cloud-backing/spec.md
**ADRs:** ADR-0016, ADR-0011, ADR-0014

**Blocked by:** 02, 04

**Status:** done

**What to build:** Once Connected, the web app Syncs on its own: at start and when the tab is shown, a few seconds after a local change, every 10 seconds while shown, never while hidden or offline. A Drawing created, edited, renamed or deleted in the web app reaches the server, and one changed on the server (another Device) reaches the web app's Gallery with a fresh thumbnail. An idle poll costs one listing. Disconnect also forgets the Sync state.

- [x] The web bindings expose the Sync step machine and the schedule
- [x] A runner answers the step's requests against the Drawing store's storage and the WebDAV protocol over `fetch`; the web stamp is modification time and size; Sync state lives in a private folder the Drawing store never lists
- [x] The loop drives the schedule with timers, tab visibility and the browser's online state; the Gallery's changes (create, rename, duplicate, import, delete, autosave) count as local changes
- [x] The Gallery relists and refreshes the thumbnails of the Drawings a step changed
- [x] Vitest with two Devices over the in-memory WebDAV server: create, edit, rename and delete in both directions; an idle poll is one listing with no transfer; the schedule with fake timers (debounce, poll while shown, nothing hidden or offline, at once when shown again); Disconnect keeps Drawings and forgets state
