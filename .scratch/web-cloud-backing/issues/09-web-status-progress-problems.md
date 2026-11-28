# 09: Web: status, progress and problems

Spec: .scratch/web-cloud-backing/spec.md
**ADRs:** ADR-0011, ADR-0016

**Blocked by:** 05

**Status:** done

**What to build:** The user can see what Cloud Backing does and fix what blocks it. Settings shows the status (Not synced yet, Up to date, Syncing, Offline, Access lost, Full) and the time of the last Sync. The Gallery shows "Syncing N of M Drawings" while Drawings transfer and a warning icon while Sync is blocked. When access is lost Settings offers a password field and Reconnect, and Sync resumes where it stopped. When the server is full, downloads go on and the warning clears once there is space. Offline, Sync waits longer after each failure and Syncs at once when the browser is online again.

- [x] Status, progress and last Sync time reported by the module and shown in Settings and the Gallery, with the native app's wording
- [x] Reconnect with a new password resumes Sync
- [x] Vitest over the in-memory WebDAV server: progress counts; wrong credentials give Access lost until Reconnect; 507 gives Full while downloads continue, cleared when uploads succeed; a failing network gives Offline with backoff, and coming online Syncs at once
- [x] Checked by eye with the Chrome DevTools MCP at phone and desktop widths
