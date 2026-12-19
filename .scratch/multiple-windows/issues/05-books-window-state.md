# 05: Books: Window state split

Spec: .scratch/multiple-windows/spec.md
**ADRs:** ADR-0046

**What to build:** What a Window shows of Books moves from the shared Library model into the Window state: the open Book and choosing files to import. The shared Library model keeps the Books, the Library sort, Highlight Colors, imports, Reading Progress and the Share handoff. The Reader and Import menus act on the focused Window. Nothing visible changes in the one window.

**Blocked by:** 01

**Status:** ready-for-agent

- [ ] Unit test: two Window states over one Library model each keep their own open Book.
- [ ] Unit test: Reading Progress saved from one Window state is what the Library holds for all.
- [ ] The Reader and Import menus act on the focused Window.
- [ ] `LibraryModelTests` is moved to whichever side owns each behaviour and passes; Books UI tests pass; `make check` passes.
