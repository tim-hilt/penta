# 09: OneDrive

Spec: .scratch/cloud-backing/spec.md
**ADRs:** ADR-0011, ADR-0012

**Blocked by:** 08

**Status:** done

**What to build:** The user picks OneDrive and taps "Connect"; Microsoft's sign-in page opens, and after consent the Drawings Sync with `Apps/ExcalidrawNative`, using only `Files.ReadWrite.AppFolder`. Reuses the OAuth and HTTP groundwork from 08.

Human prerequisite: an Azure app registration named "ExcalidrawNative" for personal Microsoft accounts. Leaf's registration is not reused.

- [x] OAuth sign-in with `Files.ReadWrite.AppFolder`; cancelling does nothing
- [x] Work and school accounts are refused with "not supported"
- [x] OneDrive storage implements the storage interface, including change markers, in the app folder
- [x] The Connected row shows the OneDrive icon and the account
- [x] Revoked access shows "Access lost" with Reconnect; a full OneDrive shows "OneDrive is full"
- [x] Tested against a local fake HTTP server answering like Microsoft's OAuth and Graph APIs (as in Leaf)
