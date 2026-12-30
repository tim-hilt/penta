# 31: Objects on the web: Notes

Spec: .scratch/zero-dependencies/spec.md
**ADRs:** ADR-0014, ADR-0016

**What to build:** The web backend carries objects. Notes is the first Context to use them.

**Blocked by:** 30

**Status:** in-review

- [x] Classes with constructors, static constructors that may throw, methods and getters; objects as arguments and results
- [x] `free()` works as today, with `FinalizationRegistry` as the fallback; using a freed object or freeing it twice throws a clear error instead of touching memory
- [x] Calling into an object that is in use further up the stack is an error, never undefined behaviour
- [x] The test interface covers lifetimes, misuse and throwing constructors
- [x] The search match type that Notes shares with Bookmarks is declared once
- [x] All of Notes uses it, and its `wasm-bindgen` declarations are gone
- [x] Functions still bound by `wasm-bindgen` that take a Note store get it through one small, documented bridge for all stores, which ticket 35 removes
- [x] `make check` and `make web-test-browser` pass

## Comments

- ADR-0049 (Web objects). A class over a `u32` handle into a table of `Arc`s in `web/runtime.rs` (slot and generation, no `unsafe`); `web/runtime_objects.js` has the finalizer, `free()` and the in-use check. Errors: "<Class> is freed already", "<Class> is freed and can't be used", "<Class> is in use: …", `TypeError` for a wrong class.
- Test interface: the objects of `crates/bindings-test` moved to `interface/objects.bind`, which both backends generate; Vitest (`Bindings.test.ts`) covers lifetimes, misuse, a call from within a call (JavaScript run while a call writes its arguments), the finalizer (`--expose-gc` through `node:v8`), throwing constructors and leaks.
- Notes: `crates/web/interface/notes.bind`; `NoteStore.folder()`/`textFiles()` are free functions `notesFolder`/`notesTextFiles` (no static functions in objects), so `StoreKind` has `create()`. `Note` and `ListedNote` are plain records: their `free()` calls are gone.
- `ArticleMatch` is declared once, in `interface/search.bind`, over the Bookmarks' `wasm-bindgen` struct until ticket 33 (which still returns it from `searchArticle`); `first_match` moved to `search.rs`.
- Bridge: `bridgeHandle(store)` (JavaScript) and `crates/web/src/bridge.rs`; `renameTag` and `CommandSearch` take the Note store as a number.
- `make check` and `make web-test-browser` pass; the Docker CGI test was skipped (Docker not running). Web `.wasm` 1,665,429 bytes before the bundler (was 1,671,063).
