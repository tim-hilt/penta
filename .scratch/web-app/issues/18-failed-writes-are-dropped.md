# A failed write of Tasks, Notes or Bookmarks is never retried

Status: needs-triage
Spec: ../spec.md
**ADRs:** none

`TaskFiles`, `NoteFiles` and `BookmarkFiles` take the store's changes before writing them. If a write fails (storage full), the UI says so, but those files are not written again unless they change again, so the change is gone after a reload.
