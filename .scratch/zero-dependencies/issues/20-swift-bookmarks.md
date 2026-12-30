# 20: Bookmarks use our Swift bindings

Spec: .scratch/zero-dependencies/spec.md
**ADRs:** ADR-0007, ADR-0017

**What to build:** Saving, reading and marking up Bookmarks goes through the generated bindings, in the app and in the Share extension.

**Blocked by:** 17

**Status:** done

- [x] All of Bookmarks moves; its `uniffi` declarations and mirrors are gone
- [x] The stores' bridge from ticket 17 covers the Bookmark store
- [x] The Share extension saves a page and a PDF as before, and hasn't grown
- [x] `make bench` shows no regression; `make sizes` is recorded under Comments; it may grow only by what two binding runtimes side by side cost, which is noted and gone by ticket 28
- [x] `make check`, `make test` and the affected tests of `make test-ios` pass

## Comments

- `interface/bookmarks.bind`; `crates/bindings/src/bookmarks.rs` keeps only what the interface adds (the flat Markup types, `ArticleText` and `BookmarkStore` over the core's, errors as `Failed { message }`). `uniffi` declares none of Bookmarks. Core records (`Bookmark`, `Details`, `Article`, `Saved`, …) are bound directly, no mirrors.
- The core's `Rgb` is still `uniffi`'s for Books, so the Bookmarks' is `ArticleColor` until ticket 23. The interface has no map: images go as `[DownloadedImage]` (address, bytes). `ArticleText(article:)` is as before: the generator makes a constructor `new` the class's `init` (review).
- The bridge covers the Bookmark store: `CommandSearch.start` and `renameTag` take its handle next to the Note store's.
- Share extension: pages and PDFs go through the same `BookmarkStore.save`, the Share and app tests pass. It grew (Mac 1,062,568 → 1,079,320, +16,752; iOS 1,075,920 → 1,092,512, +16,592): it now links the generated wire runtime next to `uniffi`'s, which is the cost of two runtimes and goes with ticket 28.
- `make bench` (`make bindings-bench`: 0.21, 0.08, 0.75, 0.73, 0.97, 0.11) shows no regression. `make sizes` (2026-12-30), against before: Mac executable 6,531,400 (−16,480), Mac Share extension 1,079,320 (+16,752), iOS executable 6,492,672 (−16,368), iOS Share extension 1,092,512 (+16,592), iOS `.ipa` 3,892,224 (−4,257), web `.wasm` 1,671,785 (±0), JavaScript 396,928 (±0).
- Tests: `make check` (web CGI test skipped, Docker not running) and `make test` pass but for `URLSessionSenderTests.aBodyOfSeveralHundredMegabytesNeverFillsMemory`, the flaky test of ticket 42. On the iOS simulator the Article, Bookmarks, Command Menu, Open Items, Save Stage, Share extension, Tasks and App views and navigation tests pass.
