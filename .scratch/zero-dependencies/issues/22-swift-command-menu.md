# 22: The Command Menu uses our Swift bindings

Spec: .scratch/zero-dependencies/spec.md
**ADRs:** ADR-0007, ADR-0017

**What to build:** The Command Menu goes through the generated bindings, and the temporary bridge for stores is gone.

**Blocked by:** 21

**Status:** ready-for-agent

- [ ] All of the Command Menu moves; its `uniffi` declarations and mirrors are gone
- [ ] The bridge from ticket 17 and its tests are removed; no trace of it is left
- [ ] `make bench` shows no regression; `make sizes` is recorded under Comments; it may grow only by what two binding runtimes side by side cost, which is noted and gone by ticket 28
- [ ] `make check`, `make test` and the affected tests of `make test-ios` pass
