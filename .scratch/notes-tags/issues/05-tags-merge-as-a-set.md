# 05: Tags merge as a set on Sync

Spec: .scratch/notes-tags/spec.md
**ADRs:** ADR-0032, ADR-0035

**Status:** done

**Blocked by:** 02, 03

**What to build:** a Note's Tags changed on two Devices merge as a set against the base, as Tasks' do. Tags added on either side are kept. A Tag Removed on either side is gone, even if the other side added a different one. Without a base, the sides are united. Tags changed on one Device and the Body edited on another are both kept. A Tag added on another Device reaches `Tags/tags.json` on this one.

- [x] Merge tests: Tags added on both sides united; a Remove against an add elsewhere; Tags against a Body edit; no base
- [x] Two-Device test: a tagged Note with an Image Synced; Tags changed on both Devices end up united
- [x] `make check` passes
