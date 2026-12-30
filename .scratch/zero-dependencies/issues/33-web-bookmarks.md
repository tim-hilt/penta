# 33: Bookmarks use our web bindings

Spec: .scratch/zero-dependencies/spec.md
**ADRs:** ADR-0014, ADR-0016

**What to build:** Saving, reading and marking up Bookmarks in the web app goes through the generated bindings.

**Blocked by:** 31

**Status:** in-review

- [x] All of Bookmarks moves, including its images and the Highlight palette; its `wasm-bindgen` declarations and needless `free()` calls are gone
- [x] The stores' bridge from ticket 31 covers the Bookmark store
- [x] `make check` and `make web-test-browser` pass

## Comments

- `crates/web/interface/bookmarks.bind`; `BookmarkStore.folder()`/`textFiles()` are free functions `bookmarksFolder`/`bookmarksTextFiles`. `Details` and `Article` are the core's records; `Bookmark` (progress laid flat), `Saved`, the Markup and the Palette keep `u32` offsets and `0xRRGGBB` colors, so JavaScript has numbers, not `BigInt`s. `Images` became a list of `DownloadedImage`; the `free()` calls and `Draft` discarding are gone.
- `ArticleMatch` is declared in `search.rs` now. `CommandSearch` and `renameTag` take the Bookmark store through `bridgeHandle` too.
- Fix: the generated record readers and writers (`readArticle`) clashed with a function of that name; they are `_readArticle`/`_writeArticle` now, with a test.
- `make check` and `make web-test-browser` pass; the Docker CGI test was skipped (Docker not running).
