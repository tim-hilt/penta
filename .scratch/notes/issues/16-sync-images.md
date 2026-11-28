# 16: Images follow their Note in Sync

Spec: .scratch/notes/spec.md
**ADRs:** ADR-0029, ADR-0031

**Status:** done

**Blocked by:** 09, 10, 15

**What to build:** Note Images Sync unmerged and are paired by their unique file name, so they follow their Note's Moves on every Device.

- [x] Two-Device tests: an Image arrives with its Note, follows a Move, survives Delete of one of two Notes showing it
- [x] `make check` passes
