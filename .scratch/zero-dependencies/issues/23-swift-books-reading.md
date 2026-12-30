# 23: Reading Books uses our Swift bindings

Spec: .scratch/zero-dependencies/spec.md
**ADRs:** ADR-0007, ADR-0017

**What to build:** Opening an EPUB, Book Search, the Table of Contents and going Back go through the generated bindings.

**Blocked by:** 18

**Status:** in-review

- [x] The text, search, EPUB, Table of Contents and jump history objects, their callbacks and types move; their `uniffi` declarations and mirrors are gone
- [x] Types that the Library shares are declared once; what `uniffi` still needs until the next ticket is marked and goes there
- [x] A Book Search over a long PDF, which calls back for every page, is measured before and after and no slower
- [x] `make check`, `make test` and the affected tests of `make test-ios` pass

## Comments

- `interface/books.bind` holds all of Books, the Library too: `Library.open_epub` gives an `EpubBook`, and `Place`, `Entry`, `Rgb`, `Highlight` and the like are shared, so splitting would have meant `uniffi` mirrors of the Reader's objects. `crates/bindings/src/books.rs` keeps only what the interface adds (flat `Book`, `FoundMatch`, `SearchExcerpt`, `ListedLibrary`, `ImportResult`, owned callbacks, objects over the core's). `uniffi` declares none of Books; `Rgb` is declared once: Bookmarks' `ArticleColor` is `Rgb` again, with its conversions gone. Ticket 24 is left only its remaining checks.
- Swift names follow the generator: `LibraryError` is `.failed(message:)`, `.unsupportedFormat`, …; `PdfProblem` is `.unreadable`/`.locked`, thrown typed by `PdfReader.read`; `Library.import` is `importFile` (`import` is reserved in the interface format).
- The generated callback proxy silences an unused `Encode` import.
- Book Search over 20,000 PDF pages, each calling back for text, number and match place (best of 7, temporary test on the Mac): 187.8 ms before, 98.7 ms after.
- `make bindings-bench` (0.25, 0.08, 0.77, 0.81, 0.98, 0.11). `make sizes`, against ticket 22: Mac executable 6,447,848 (−50,048), Mac Share extension 1,145,960 (+33,104), iOS executable 6,426,240 (−16,832), iOS Share extension 1,158,768 (+32,912), iOS `.ipa` 3,880,358 (−12,628), web `.wasm` 1,671,785 (±0), JavaScript 396,928 (±0). The Share extension compiles all of the generated Swift; the runtime of `uniffi` goes with ticket 28.
- Tests: `make check` (web CGI test skipped, Docker not running) and `make test` pass. On the iOS simulator the Library model, Book Search, Table of Contents, Reading State, EPUB and PDF Reader, Library window, Bookmarks model, Scrubber and Book Info tests pass.
