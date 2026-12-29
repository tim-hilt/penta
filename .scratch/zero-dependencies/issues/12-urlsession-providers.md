# 12: Google Drive and OneDrive through `URLSession`

Spec: .scratch/zero-dependencies/spec.md
**ADRs:** ADR-0012

**What to build:** Signing in to Google Drive and OneDrive, renewing tokens and Syncing with them use the sender from ticket 11.

**Blocked by:** 11

**Status:** ready-for-agent

- [ ] Sign-in, token renewal, listing, chunked uploads, downloads and deletes go through it; all provider tests pass
- [ ] The provider APIs' redirects are handed back, not followed, and the download URL is asked without the API's token: tested with the Swift sender against a local server
- [ ] A rotated refresh token still reaches the keychain
- [ ] Sign-in, token renewal and a Sync with each provider are tested end to end through the Swift sender against local fake servers; real accounts are not needed here and are left to ticket 41
- [ ] `make check`, `make test` and the affected tests of `make test-ios` pass
