# 06: Folders on Apple

Spec: .scratch/notes/spec.md
**ADRs:** ADR-0030

**Status:** in-review

**Blocked by:** 04

**What to build:** Notes live in nested Folders, real directories under `Notes/`. Mac and iPad show three columns (Folder tree as an outline, Notes list, editor); iPhone pushes them. The top level is selectable. "New Folder" in the tree's toolbar and context menu creates inside the selected Folder; "Rename" in the context menu, Return on Mac. A Folder lists its Folders by name, then its Notes newest first; empty Folders stay. New Notes go into the selected Folder. Delete a Folder confirms with the counts of Notes and Folders and Deletes everything in it. The app reopens on the last Folder and Note.

- [x] Store tests: create, rename, list, Delete a Folder, count contents
- [x] Names refused with a typed reason: empty, `/`, leading `.`, case-insensitive clash among siblings
- [x] Folder tree interface for the sidebar
- [x] `NotesModelTests` for creating, renaming and Deleting Folders
- [ ] Layout checked with `make screenshot SCREEN=notes` on mac, ipad, iphone, light and Dark mode (ipad, iphone done; mac blocked by a locked screen)
- [x] `make check` passes
