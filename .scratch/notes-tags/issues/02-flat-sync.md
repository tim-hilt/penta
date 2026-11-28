# 02: Flat Sync

Spec: .scratch/notes-tags/spec.md
**ADRs:** ADR-0020, ADR-0031, ADR-0035

**Status:** done

**Blocked by:** 01

**What to build:** Sync is flat again: Notes Sync like Bookmarks and Tasks, as `<id>.md` files and Images paired by name and merged by the Notes hook. The nested-path support of ADR-0031 goes. That covers:

- the merge hook's `has_directories`;
- storages and Cloud Providers walking subdirectories and keeping empty directories (WebDAV back to one Depth 1 listing);
- the local directory walk;
- pairing Notes by Item ID across paths;
- the paths kept in the Sync state on Apple and the web;
- `FileFolder`'s `nested` mode.

Subdirectories in the cloud `Notes/` folder are left alone, as Drawings' are.

- [x] Two-Device test: a Note with an Image reaches the other Device and the cloud as flat files
- [x] Two-Device test: a stray subdirectory in the cloud `Notes/` folder is left alone and not downloaded
- [x] The nested-path tests (storage conformance, WebDAV walk, Moves, Delete a Folder, nested Sync history, web runner) are deleted with their code
- [x] The other Contexts' Sync tests pass unchanged
- [x] `make check` passes

**Notes:** `webdav::tests` (rclone server) failed 3 of 18 once under the full-workspace load and passed on rerun, with and without this change.
