# 07: Web: changes merged live into the open Drawing

Spec: .scratch/web-cloud-backing/spec.md
**ADRs:** ADR-0016, ADR-0011, ADR-0014

**Blocked by:** 05

**Status:** done

**What to build:** With a Drawing open in the web app, changes from other Devices appear in it live: no undo step, Selection, Text view and viewport kept, an Element in an unfinished drag, Stroke or text edit kept at its local version until the interaction ends. A Drawing renamed by Sync stays open under its new name; one deleted by Sync stays open and is written again by its next save. Sync writes and the open Drawing's autosaves never interleave inside one file.

- [x] The web bindings expose the Editor's "merge Synced bytes"; `Core.test.ts` shows a merged remote Element and no added undo step
- [x] The open Drawing takes Sync's bytes through the merge instead of reopening, follows renames and survives deletes
- [x] Sync writes go through the same ordered writes as the open Drawing's saves
- [x] Vitest: a remote edit reaches the open Drawing's Editor without an undo step; undo still undoes the user's own last change; rename and delete of the open Drawing behave as above
