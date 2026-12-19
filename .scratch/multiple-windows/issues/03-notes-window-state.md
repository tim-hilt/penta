# 03: Notes: Window state split

Spec: .scratch/multiple-windows/spec.md
**ADRs:** ADR-0046

**What to build:** What a Window shows of Notes moves from the shared Notes model into the Window state: the Tag filter, the open Note, the match being revealed and the Note just added. The shared Notes model keeps the Notes, their Tags and their operations. Two Window states each keep their own Tag filter and open Note. Nothing visible changes in the one window.

**Blocked by:** 01

**Status:** ready-for-agent

- [ ] Unit test: two Window states over one Notes model keep their own Tag filter and open Note.
- [ ] Unit test: a Note saved through one Window state shows, renamed, in the other's list.
- [ ] Adding a Note opens it in the Window it was added from, tagged with that Window's Tag filter.
- [ ] `NotesModelTests` is moved to whichever side owns each behaviour and passes; Notes UI tests pass; `make check` passes.
