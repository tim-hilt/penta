# 02: Three-way line merge in `penta-base`

Spec: .scratch/notes/spec.md
**ADRs:** ADR-0032

**Status:** done

**Blocked by:** None (can start immediately)

**What to build:** A dependency-free three-way merge of texts by line: base, local, remote and which side is newer in, merged text out. Changes to different lines are all kept, and overlapping hunks take the newer side. It has no callers yet; Notes Sync uses it in 13.

- [x] Tested in the source file: edits on different lines on both sides kept
- [x] Same lines changed on both sides take the newer side, whichever side is local (both Devices agree)
- [x] Insertions at the same spot, a deletion against an edit, an empty base, a missing trailing newline
- [x] Line endings preserved
- [x] `make check` passes
