# 11: `cloud connect|disconnect|status` and `penta sync`, standalone

Spec: .scratch/cli/spec.md
**ADRs:** ADR-0043, ADR-0012, ADR-0020

**What to build:** `penta cloud connect --provider webdav --url <url> --user <user>` prompts for the password with echo off, or reads it with `--password-stdin`, keeps the account in a `0600` file and runs the first Sync. `penta cloud disconnect` stops Cloud Backing and keeps every Task. `penta cloud status` shows the Cloud Provider, the server, the last Sync and any error. `penta sync` runs one Sync now and reports it.

**Blocked by:** 01, 10

**Status:** ready-for-agent

- [ ] `connect` refuses any `--provider` but `webdav`, an `http://` URL, a wrong password and a non-WebDAV server, worded as in the app
- [ ] The password is never accepted as an argument; the account file is created with mode `0600`
- [ ] Connecting merges the Device's Tasks with the server's, as the app does
- [ ] `disconnect` forgets the account and Sync state and keeps every Task
- [ ] `status` shows Cloud Provider, server, last Sync and error, as text or JSON
- [ ] `sync` runs one Sync and reports what it did, or busy/failed with exit 1
- [ ] Tested against a directory storage and the fake HTTP server, through the entry point
- [ ] `make check` passes
