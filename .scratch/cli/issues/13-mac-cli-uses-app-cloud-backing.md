# 13: The Mac CLI uses the app's Cloud Backing

Spec: .scratch/cli/spec.md
**ADRs:** ADR-0043

**What to build:** On the Mac the Swift Host loads, saves and clears the WebDAV account through the app's own credentials (URL and username in the app's defaults, the password in the Keychain), so the CLI uses the Connection made in the app and vice versa. The running app re-reads the Connection when it comes to the front, so it notices a Connect or Disconnect made by the CLI.

**Blocked by:** 02, 11

**Status:** in-review

- [x] `penta cloud status` in Terminal shows the Connection made in the app
- [x] A Connect or Disconnect in the CLI shows in the app after it comes to the front
- [x] A unit test round-trips the account between the Swift Host and the app's credentials
- [x] The Keychain asks no extra permission for the CLI
- [x] `make check` passes
