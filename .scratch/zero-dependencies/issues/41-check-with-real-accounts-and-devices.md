# 41: Check with real accounts and Devices

Spec: .scratch/zero-dependencies/spec.md
**ADRs:** ADR-0012

**What to build:** Nothing. The user checks what no agent can: real provider accounts and real Devices. It blocks no other ticket. Google Drive and OneDrive aren't in use at the moment, so they can wait until they are. File a new issue for anything that fails.

**Blocked by:** 40

**Status:** ready-for-human

- [ ] The user's own WebDAV server Syncs from the Mac, iPhone, iPad and the web app, without Connecting again after the update
- [ ] `penta sync` works in Terminal with the installed app
- [ ] Drawing in the 5,000-Element Benchmark Scene stays smooth on the iPhone and iPad
- [ ] Low priority: signing in to Google Drive, then a Sync up and down, and another after an hour, when the token has been renewed
- [ ] Low priority: the same with OneDrive, with a personal account
