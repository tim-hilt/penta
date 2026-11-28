# 14: Sync Folders

Spec: .scratch/notes/spec.md
**ADRs:** ADR-0020, ADR-0030, ADR-0031

**Status:** done

**Blocked by:** 03, 06, 08, 13

**What to build:** Sync carries the Notes directories: Notes in Folders and empty Folders reach every Device, and the cloud holds the same directories. Delete a Folder on one Device Deletes the Notes beneath it that another only edited; Notes created there on the other Device land at the top level. The Sync state remembers nested paths safely on Apple and the web; the web runner lists, reads and writes them.

- [x] Merge hook says whether its Context has directories; only Notes does
- [x] Two-Device tests: a Note in a nested Folder, an empty Folder, Delete a Folder against an edit inside and against a new Note inside
- [x] Web runner test with nested paths
- [x] `make check` passes
