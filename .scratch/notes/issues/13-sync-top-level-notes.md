# 13: Sync top-level Notes

Spec: .scratch/notes/spec.md
**ADRs:** ADR-0016, ADR-0020, ADR-0021, ADR-0032

**Status:** done

**Blocked by:** 02, 04, 05

**What to build:** Cloud Backing Syncs `Notes/` on Apple and the web, as one more Context folder in the same progress and status. A Notes merge hook merges three-way: the Title takes the side changed since the base, or the newer `updated` when both changed; the Body uses the line merge; without a base the newer side wins whole.

- [x] Two-Device tests over a directory storage: a new Note arrives, edits on different Body lines both kept, the same lines take the newer side, both Titles changed take the newer
- [x] Merge hook tests beside the Tasks hook's
- [x] `CloudBackingNotes.test.ts` like `CloudBackingTasks.test.ts`
- [x] Drawings, Tasks and Books Sync unchanged
- [x] `make check` passes
