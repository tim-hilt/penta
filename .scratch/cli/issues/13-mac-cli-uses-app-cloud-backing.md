# 13: The Mac CLI uses the app's Cloud Backing

Spec: .scratch/cli/spec.md
**ADRs:** ADR-0043

**What to build:** On the Mac the Swift Host loads, saves and clears the WebDAV account through the app's own credentials (URL and username in the app's defaults, the password in the Keychain), so the CLI uses the Connection made in the app and vice versa. The running app re-reads the Connection when it comes to the front, so it notices a Connect or Disconnect made by the CLI.

**Blocked by:** 02, 11

**Status:** ready-for-agent

- [ ] `penta cloud status` in Terminal shows the Connection made in the app
- [ ] A Connect or Disconnect in the CLI shows in the app after it comes to the front
- [ ] A unit test round-trips the account between the Swift Host and the app's credentials
- [ ] The Keychain asks no extra permission for the CLI
- [ ] `make check` passes
