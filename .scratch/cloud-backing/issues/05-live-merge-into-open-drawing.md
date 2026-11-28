# 05: Changes from other Devices appear live in the open Drawing

Spec: .scratch/cloud-backing/spec.md
**ADRs:** ADR-0011, ADR-0006, ADR-0007

**Blocked by:** 03

**Status:** done

**What to build:** When Sync rewrites the file of the open Drawing, the app doesn't reload it but hands the new bytes to the Editor, which merges them into the Scene live. Remote changes are not undo steps; the Selection, the Text view and the viewport stay; an Element being dragged, drawn or typed into keeps the user's version until the interaction ends. A Drawing renamed by Sync stays open under its new name; one deleted elsewhere stays open and comes back if the user keeps editing it.

- [x] Core Editor: a "merge Synced bytes" operation applies the merge to the Scene, tested in a new core integration module
- [x] It records no undo step: undo afterwards undoes the user's last own change, and redo is unaffected
- [x] The Selection is kept, minus Elements now deleted; an open Text view and the viewport are kept
- [x] An Element in an unfinished drag, stroke, point edit or text edit keeps its local version until the interaction ends; then the normal version rule applies
- [x] Exposed through UniFFI (ADR-0007)
- [x] Client: a file rewritten by Sync while open is merged, not reloaded (`OutsideChangesTests`), and the open Drawing's own autosave doesn't overwrite the merged result
- [x] Client: a rename by Sync is followed as renames from Files and Finder already are
- [x] Client: a Drawing deleted by Sync while open stays open; editing it makes it come back (edit wins over delete)
