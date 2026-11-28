# 07: iCloud Drive

Spec: .scratch/cloud-backing/spec.md
**ADRs:** ADR-0011, ADR-0012

**Blocked by:** 06

**Status:** in-review

**What to build:** The user picks iCloud Drive in Settings and taps "Connect". The first time, the system's folder picker asks them to grant iCloud Drive itself (no paid Apple Developer membership, so no app container); the grant is kept and the Drawings Sync with `iCloud Drive/ExcalidrawNative` through the directory storage. iCloud Drive's not-yet-downloaded files are fetched when needed.

- [x] One "Connect" button; cancelling the picker does nothing
- [x] Granting any folder other than the iCloud Drive root is refused with an explanation
- [x] iCloud Drive off or not signed in: "Turn on iCloud Drive in Settings" (in the wrong-folder message; see Comments)
- [x] The grant is kept across launches (security-scoped bookmark) on iOS, iPadOS and macOS
- [x] `ExcalidrawNative` is created in iCloud Drive if missing; the Connected row shows the iCloud Drive icon and the folder
- [x] A `.name.icloud` placeholder is treated as absent while the client is asked to download it; a later poll finds the file (directory storage tests)
- [x] A lost grant shows "Access lost" with Reconnect
- [ ] iCloud Drive's full storage shows "iCloud Drive is full"

## Comments

Review of the spec (cloud-backing):

- The check for iCloud Drive being off used `FileManager.ubiquityIdentityToken`. That is nil for any app without the iCloud capability (Apple QA1935), and this app can't have the capability, so Connect was always refused. The check is gone. The picker opens directly, and the wrong-folder message now also says to turn on iCloud Drive in Settings if it is missing. The core still reports `ICloudDriveUnavailable` when the granted root is gone.
- "iCloud Drive is full" is not implemented. Writes into the iCloud Drive folder succeed locally even when the account is full; only the system's later upload fails. To detect it, the client needs to read `URLResourceKey.ubiquitousItemUploadingErrorKey` (or use an `NSMetadataQuery`) on the files Sync wrote, and report it to the loop as `StorageFull`.
- Not tried on a device yet: the grant, the bookmark across launches, and placeholder downloads.
