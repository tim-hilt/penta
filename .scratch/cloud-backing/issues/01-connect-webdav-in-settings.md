# 01: Connect a WebDAV server in a new Settings screen

Spec: .scratch/cloud-backing/spec.md
**ADRs:** ADR-0012, ADR-0009, ADR-0007, ADR-0001

**Blocked by:** None (can start immediately)

**Status:** done

**What to build:** The user opens a new Settings screen (the standard Settings window with ⌘, on the Mac; a sheet from a gear button in the Gallery on iPhone and iPad), which holds only Cloud Backing. They pick WebDAV from a Cloud Provider picker showing each provider's icon (only WebDAV is enabled for now), enter server URL, username and password, and Connect. Connecting checks the server, creates the `ExcalidrawNative` folder under the URL and keeps the credentials in the keychain; the Connected row shows the WebDAV icon and the server. Disconnect forgets the credentials. Nothing Syncs yet. Behind it is the new `crates/cloud` crate (ADR-0012), copied from Leaf and adapted: the storage interface, the directory storage, the WebDAV storage and the HTTP client on the system's TLS on Apple platforms.

- [x] `crates/cloud` exists beside the core and is exposed through the bindings; the core still has no dependencies (ADR-0009)
- [x] Storage interface: put, get, list, delete; a listing gives per blob its name and a change marker that differs once the blob is overwritten (ETag, or modified time and size)
- [x] Directory storage implements it (used in tests as the stand-in cloud, later for iCloud Drive), tested for overwrite markers and atomic writes
- [x] WebDAV storage implements it, tested against `rclone serve webdav` over a 30-day self-signed certificate (skipped cleanly without rclone or openssl), as in Leaf
- [x] Connect fails, with a message each, on: an `http://` URL (refused before any request), wrong username or password, a server that isn't WebDAV, an unreachable server or untrusted certificate
- [x] On Apple platforms TLS is the system's (a certificate from a CA the Device trusts works); elsewhere rustls
- [x] Connect creates `ExcalidrawNative/` if missing and reuses it if present
- [x] Credentials live in the keychain and survive relaunch; the Connected row is shown again after relaunch
- [x] Disconnect removes the credentials from this Device only and returns Settings to the picker
- [x] Settings opens with ⌘, on the Mac and from a gear button in the Gallery on iPhone and iPad; `make screenshot` shows it on all three
- [x] A self-hosting guide (rclone on a Raspberry Pi behind a Cloudflare Tunnel, as in Leaf) names the `ExcalidrawNative` folder
- [x] The release app's size before and after the crate is measured and recorded in ADR-0012
