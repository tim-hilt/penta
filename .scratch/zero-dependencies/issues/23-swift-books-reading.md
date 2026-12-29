# 23: Reading Books uses our Swift bindings

Spec: .scratch/zero-dependencies/spec.md
**ADRs:** ADR-0007, ADR-0017

**What to build:** Opening an EPUB, Book Search, the Table of Contents and going Back go through the generated bindings.

**Blocked by:** 18

**Status:** ready-for-agent

- [ ] The text, search, EPUB, Table of Contents and jump history objects, their callbacks and types move; their `uniffi` declarations and mirrors are gone
- [ ] Types that the Library shares are declared once; what `uniffi` still needs until the next ticket is marked and goes there
- [ ] A Book Search over a long PDF, which calls back for every page, is measured before and after and no slower
- [ ] `make check`, `make test` and the affected tests of `make test-ios` pass
