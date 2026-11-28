# 08: Google Drive

Spec: .scratch/cloud-backing/spec.md
**ADRs:** ADR-0011, ADR-0012

**Blocked by:** 06

**Status:** done

**What to build:** The user picks Google Drive and taps "Connect"; Google's sign-in page opens in the system's web authentication session, and after consent the Drawings Sync with `My Drive/ExcalidrawNative`. The app requests only `drive.file`, so it sees only files it created. `crates/cloud` runs the OAuth sign-in (PKCE) and refreshes tokens itself; the client only shows the page, hands back the redirect and stores rotated refresh tokens in the keychain. This builds the OAuth groundwork OneDrive reuses.

Human prerequisite: a Google Cloud project with an OAuth client per platform, all in that one project, published "In production". Leaf's project is not reused.

- [x] OAuth sign-in with PKCE and the `drive.file` scope; cancelling the sign-in page does nothing; refusing consent shows "access denied"
- [x] Access tokens refreshed by the crate; rotated refresh tokens handed to the client and stored in the keychain
- [x] Google Drive storage implements the storage interface, including change markers, in `My Drive/ExcalidrawNative`, created if missing
- [x] Deletes are permanent
- [x] The Connected row shows the Google Drive icon and the account
- [x] Revoked access shows "Access lost" with Reconnect; a full Drive shows "Google Drive is full"
- [x] Tested against a local fake HTTP server answering like Google's OAuth and Drive APIs (as in Leaf)
