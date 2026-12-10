# 03: The app reloads Tasks changed outside it

Spec: .scratch/cli/spec.md
**ADRs:** ADR-0021

**What to build:** The app watches the Tasks folder, as Drawings already watch theirs, and reloads the Tasks whose files were created, changed or Deleted outside it, so a Task made by the CLI shows up in the open app.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] A Task file written into the Tasks folder while the app is open appears in the shown Filter
- [ ] A Task file changed outside the app updates its row; one Deleted outside the app leaves the list
- [ ] The app's own writes don't cause visible flicker or a reload loop
- [ ] A UI test covers a Task written into the folder while the app is open
- [ ] `make check` passes
