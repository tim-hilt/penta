# 07: Move Notes and Folders on Apple

Spec: .scratch/notes/spec.md
**ADRs:** ADR-0030

**Status:** done

**Blocked by:** 06

**What to build:** Notes and Folders can be Moved by dragging onto a Folder or the top level (Mac, iPad), and with "Move to…" in their context menu on every Apple device, which shows the Folder tree. A Moved Note keeps its Item ID and its `updated` is set.

- [x] Store tests: Move a Note, Move a Folder, `updated` set on Moved Notes
- [x] Refused with a typed reason: a Folder into itself or a descendant, a name clash at the destination
- [x] An open Note stays open when Moved
- [x] `NotesModelTests` for both Moves
- [x] `make check` passes
