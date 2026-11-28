# 01: Closing a Task Deletes it

Spec: .scratch/lists-and-sort/spec.md
**ADRs:** ADR-0020, ADR-0021, ADR-0026

**What to build:** User stories 44–52. On Apple and the web, Done and Rejected Delete the file of the Task and of its Open Subtasks once the Revert toast goes away (or the app goes to the background). Rows show how many Open Subtasks are left instead of "done/total". Existing Closed files stay until ticket 05.

**Blocked by:** None (can start immediately)

**Status:** done

- [x] Done and Rejected both Delete the files of the Task and its Open Subtasks after commit; nothing is Deleted before it
- [x] Revert while the toast shows leaves every file as it was
- [x] A Close against an edit made on another Device ends with the file Deleted after Sync
- [x] A Task Blocked by a Task just Closed is no longer Blocked
- [x] Rows show the number of Open Subtasks, on Apple and the web
- [x] A Link to a Closed Task behaves like a Link to a Deleted Item
- [x] `make check` passes
