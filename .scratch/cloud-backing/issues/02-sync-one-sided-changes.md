# 02: Sync Drawings changed on one side

Spec: .scratch/cloud-backing/spec.md
**ADRs:** ADR-0011, ADR-0012, ADR-0003

**Blocked by:** 01

**Status:** in-review

**What to build:** With WebDAV Connected, Drawings Sync between the Device and the cloud folder whenever only one side changed since the last Sync: a Drawing created, changed, renamed, duplicated or deleted on one Device, in Files or Finder, or directly in the server folder, shows up the same way on the other side and on other Devices. Sync runs on launch, when the app comes to the front, a few seconds after the last local change, and every 10 seconds while in front; nothing runs in the background. The Gallery relists and refreshes thumbnails of the Drawings a Sync step changed. A Drawing changed on both sides is left untouched on both until ticket 03.

- [x] Sync engine in `crates/cloud`: given the Drawings folder, a private Sync state folder and a storage, one step makes both sides agree for every Drawing changed on one side only; tested with two or three Devices (temporary folders) Syncing against one shared directory storage
- [x] Per-Device Sync state (per Drawing name: last-Synced bytes and the cloud change marker last seen) lives outside the Documents folder, is never Synced, and is forgotten on Disconnect
- [x] Created, changed and deleted Drawings reach other Devices; a rename reaches them as delete of the old name plus add of the new one; a duplicate as a new Drawing
- [x] Files edited, added or removed directly in either folder are Synced like the app's own changes
- [x] Writes to the Drawings folder are atomic; a Drawing is never half-written on either side
- [x] Unknown Element types and properties are preserved byte for byte
- [x] An idle poll is one listing request and transfers nothing; only Drawings whose change marker or local file changed are downloaded or uploaded
- [x] Sync loop with a fake clock: Syncs at once on start and on coming to the front; a burst of local changes becomes one step after the debounce; polls every 10 seconds in front; stops in the background; dropping the loop cancels a running transfer
- [x] A Drawing changed on both sides is left as it is on both sides (until 03)
- [x] The Gallery relists after a Sync step and refreshes the thumbnails of the Drawings it changed, renamed or deleted
- [ ] Demo: two simulators Connected to one rclone server see each other's new, changed, renamed and deleted Drawings within about 10 seconds

## Comments

Review of the spec (cloud-backing):

- Still open: the demo with two simulators and an rclone server.
- An idle poll is one listing request plus a scan of the Drawings folder's names and stamps (inode, modification time, size). The Sync state keeps a stamp per Drawing, taken by the scan *before* the read that found the local bytes equal to the last-Synced bytes, and dropped whenever those bytes change. A Drawing whose cloud marker and stamp both match is not read. A stamp is only kept for a file untouched for 2 seconds, so coarse file-system clocks can't hide an edit.
- An upload that another Device overwrote before the follow-up listing is caught: after that listing each uploaded blob is read back, and if it isn't what was uploaded the upload is remembered under a marker no blob has, so the next step merges the cloud's blob with it as the base. Cost: one download per uploaded Drawing. Follow-up: a `put` that returns the marker from its own response (Drive `version`, Graph `eTag`, the staged file's stat for the directory storage) would make the read-back unnecessary there; WebDAV's PUT-then-MOVE can't.
