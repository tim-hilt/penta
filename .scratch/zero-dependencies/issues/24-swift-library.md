# 24: The Library uses our Swift bindings

Spec: .scratch/zero-dependencies/spec.md
**ADRs:** ADR-0007, ADR-0017

**What to build:** Importing Books, the Gallery, Markup and Reading Progress go through the generated bindings.

**Blocked by:** 23

**Status:** ready-for-agent

- [ ] `Rgb` is declared once again: Bookmarks' `ArticleColor` (ticket 20) goes back to `Rgb`, and `RGB(_ stored: ArticleColor)` and `ArticleColor(_ color: RGB)` in `Highlight.swift` go
- [ ] All that is left of Books moves, including the custom conversion of a Book, which the interface file or plain Rust expresses without a special case in the generator
- [ ] Progress, PDF reading and Gallery callbacks arrive on the same threads as before
- [ ] Its `uniffi` declarations and mirrors, and what ticket 23 left, are gone
- [ ] `make bench` shows no regression; `make sizes` is recorded under Comments; it may grow only by what two binding runtimes side by side cost, which is noted and gone by ticket 28
- [ ] `make check`, `make test` and the affected tests of `make test-ios` pass
