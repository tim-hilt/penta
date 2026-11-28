# 06: Sync status and problems

Spec: .scratch/cloud-backing/spec.md
**ADRs:** ADR-0011, ADR-0012

**Blocked by:** 02

**Status:** done

**What to build:** The user can see what Cloud Backing is doing and is told when it can't. The Gallery shows "Syncing N of M Drawings" while Drawings transfer. Settings shows the status: up to date, Syncing, offline, and the time of the last Sync. Offline, Sync backs off and retries, and Syncs at once when the connection comes back. Lost access (changed WebDAV password) shows "Access lost" with Reconnect; a full cloud shows "<Cloud Provider> is full", keeps downloading and clears itself once there is space. Both add a warning icon to the Gallery. Picking another Cloud Provider while Connected asks for confirmation, then Disconnects.

- [x] Sync loop reports progress as Drawings done of total, and none when only nothing or state was exchanged (fake-clock tests)
- [x] Offline: no step runs; coming online Syncs at once; a failing step retries later
- [x] Lost access blocks the loop until Reconnect; Reconnect with rejected credentials blocks it again; Reconnect resumes where Sync stopped
- [x] Full storage (and exceeding a quota) blocks uploads only, keeps downloading, and clears itself when an upload succeeds
- [x] Gallery shows "Syncing N of M Drawings" during transfers and a warning icon while access is lost or the cloud is full (`GalleryTests`)
- [x] Settings shows the status and the time of the last Sync, "Access lost" with Reconnect, and "<Cloud Provider> is full"
- [x] Switching Cloud Provider while Connected asks for confirmation and Disconnects first
- [x] `CloudBackingTests` (modelled on Leaf's) cover Connect, Disconnect, Reconnect, switching with confirmation and the failure messages
