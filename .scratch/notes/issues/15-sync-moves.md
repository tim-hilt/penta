# 15: Sync Moves by Item ID

Spec: .scratch/notes/spec.md
**ADRs:** ADR-0031

**Status:** done

**Blocked by:** 07, 14

**What to build:** Sync pairs Notes by Item ID, not path, and treats the path three-way against the one remembered. A Note Moved on one Device and edited on another ends up Moved and edited; two Moves of one Note take the newer. A Folder renamed differently on two Devices ends up with the newer name; directories emptied by Moves Sync applied are removed, Folders already empty before are kept. A Note Moved into a Folder Deleted elsewhere lands at the top level. An open Note follows its Item ID.

- [x] Merge hook gives an Item's identity; Notes give the Item ID
- [x] Two-Device tests for each case above
- [x] Apple and web keep an open Note open across a Sync Move
- [x] `make check` passes

**Review:**
- A Delete on one Device now wins over a Move on another (story 12). Before, the Moved Note came back.
- An open editor takes the Note as Sync merged it, so the next keystroke doesn't save over another Device's lines. This was missing on Apple and the web.
- A Folder Sync Deleted moves the selection out of it, and an open Note it took closes. On the web the list threw.
- Hidden files (Finder's `.DS_Store`) no longer keep a Deleted Folder, locally or on iCloud Drive.
- Filed `.scratch/notes/cloud-dir-delete-race.md`.
