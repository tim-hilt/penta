# 20: Bookmarks use our Swift bindings

Spec: .scratch/zero-dependencies/spec.md
**ADRs:** ADR-0007, ADR-0017

**What to build:** Saving, reading and marking up Bookmarks goes through the generated bindings, in the app and in the Share extension.

**Blocked by:** 17

**Status:** ready-for-agent

- [ ] All of Bookmarks moves; its `uniffi` declarations and mirrors are gone
- [ ] The stores' bridge from ticket 17 covers the Bookmark store
- [ ] The Share extension saves a page and a PDF as before, and hasn't grown
- [ ] `make bench` shows no regression; `make sizes` is recorded under Comments; it may grow only by what two binding runtimes side by side cost, which is noted and gone by ticket 28
- [ ] `make check`, `make test` and the affected tests of `make test-ios` pass
