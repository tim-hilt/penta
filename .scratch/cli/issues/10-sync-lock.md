# 10: Sync lock

Spec: .scratch/cli/spec.md
**ADRs:** ADR-0016, ADR-0020

**What to build:** The cloud crate gains a one-shot Sync over all Context folders for the CLI, and an exclusive file lock in the Sync state folder that both it and the app's existing Sync loop take, so the app and the CLI never Sync at once.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] A one-shot Sync over all Context folders exists in the cloud crate, using the existing engine
- [ ] The one-shot Sync and the Sync loop take the same exclusive lock in the Sync state folder
- [ ] A one-shot Sync waits briefly for the lock, then reports busy without touching any file
- [ ] Tests in the cloud crate show the two never run at once and the lock is released after a failed Sync
- [ ] `make check` passes
