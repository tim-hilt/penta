# 32: Markdown uses our web bindings

Spec: .scratch/zero-dependencies/spec.md
**ADRs:** ADR-0014, ADR-0016

**What to build:** Titles, Descriptions and Bodies are parsed and edited through the generated bindings in the web app.

**Blocked by:** 30

**Status:** in-review

- [x] All Markdown functions and types, the Item ID functions and the attachment file check move; their `wasm-bindgen` declarations are gone, and needless `free()` calls with them
- [x] Ranges mean the same as today, also around emoji
- [x] Parsing a long Body is measured before and after and no slower
- [x] `make check` and `make web-test-browser` pass

## Comments

- `crates/web/interface/markdown.bind` mirrors the Apple one (without `first_match`, which Search owns until ticket 33, with `title_text`); `item_id.bind` and `attachments.bind` are new, `src/item_id.rs` mirrors the bindings'. `crates/web/src/markdown.rs` and the three `lib.rs` exports are gone.
- `claimItemIds` now takes and gives `undefined` for none (was `""`); `DrawingStore` changed. Results are plain objects, so every `free()` on spans, links, ligatures and `parseTitlePlain`'s copying went (`TitleSpan`/`TitleLink` alias the generated types).
- Ranges: a Vitest case for a Title after an emoji; the core's own tests cover the rest.
- Benchmark (Node, 845,000-character Body of every block kind, best of 15): `parseDescription` 61.1 ms before, 43.2 ms after; `ligatures` 128.0 ms before, 128.2 ms after.
- `make check` and `make web-test-browser` pass; the Docker CGI test was skipped (Docker not running).
