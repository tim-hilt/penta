# 21: Tasks use our Swift bindings

Spec: .scratch/zero-dependencies/spec.md
**ADRs:** ADR-0007, ADR-0017

**What to build:** Tasks, Filters, Quick Add and renaming a Tag go through the generated bindings.

**Blocked by:** 17, 19, 20

**Status:** ready-for-agent

- [ ] All of Tasks moves, including renaming a Tag across Tasks, Notes and Bookmarks, which now takes the stores directly; the `uniffi` declarations and mirrors are gone
- [ ] The bridge remains only for the Command Menu
- [ ] Listing 1,000 Tasks from Swift is measured before and after and no slower
- [ ] `make bench` shows no regression; `make sizes` is recorded under Comments; it may grow only by what two binding runtimes side by side cost, which is noted and gone by ticket 28
- [ ] `make check`, `make test` and the affected tests of `make test-ios` pass
