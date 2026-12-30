# 24: The Library uses our Swift bindings

Spec: .scratch/zero-dependencies/spec.md
**ADRs:** ADR-0007, ADR-0017

**What to build:** Importing Books, the Gallery, Markup and Reading Progress go through the generated bindings.

**Blocked by:** 23

**Status:** done

- [x] `Rgb` is declared once again: Bookmarks' `ArticleColor` (ticket 20) goes back to `Rgb`, and `RGB(_ stored: ArticleColor)` and `ArticleColor(_ color: RGB)` in `Highlight.swift` go
- [x] All that is left of Books moves, including the custom conversion of a Book, which the interface file or plain Rust expresses without a special case in the generator
- [x] Progress, PDF reading and Gallery callbacks arrive on the same threads as before
- [x] Its `uniffi` declarations and mirrors, and what ticket 23 left, are gone
- [x] `make bench` shows no regression; `make sizes` is recorded under Comments; it may grow only by what two binding runtimes side by side cost, which is noted and gone by ticket 28
- [x] `make check`, `make test` and the affected tests of `make test-ios` pass

## Comments

- Ticket 23 already moved the Library, Gallery, Markup and Reading Progress into `interface/books.bind` (see its Comments), including `Rgb` declared once (Bookmarks' `ArticleColor` and the `Highlight.swift` conversions are gone) and the flat `Book` in `crates/bindings/src/books.rs`; this ticket was verification. `uniffi` is left only for Drawing files, the editor's measurer, Cloud and the transport (tickets 25 to 27).
- `make bench`: Book Search 65.2 ms (EPUB, 18,811 matches), library of 500 EPUBs 16.9 ms, command menu 89.4 ms; no regression. `make bindings-bench` (0.25, 0.08, 0.79, 0.86, 0.97, 0.11).
- `make sizes`, identical to ticket 23: Mac executable 6,447,848, Mac Share extension 1,145,960, iOS executable 6,426,240, iOS Share extension 1,158,768, iOS `.ipa` 3,880,358, web `.wasm` 1,671,785, JavaScript 396,928. The growth over ticket 22 is the second runtime beside `uniffi`, gone with ticket 28.
- Tests: `make check` (web CGI test skipped, Docker not running) and `make test` pass. On the iOS simulator the Library model, Book Search, PDF and EPUB Reader, Library window, Book Info and Shared Book tests pass.
- Callback threads (review): the generated proxies call Swift synchronously on the thread Rust calls from, as `uniffi`'s did, so Progress, PDF reading and Gallery callbacks arrive where they did.
