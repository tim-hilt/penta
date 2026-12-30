# 19: Markdown uses our Swift bindings

Spec: .scratch/zero-dependencies/spec.md
**ADRs:** ADR-0007, ADR-0017

**What to build:** Titles, Descriptions and Bodies are parsed and edited through the generated bindings.

**Blocked by:** 16

**Status:** in-review

- [x] All Markdown functions and types, and the Item ID functions, move; their `uniffi` declarations and mirrors are gone
- [x] Ranges mean the same as today, also around emoji and combining marks
- [x] Parsing a long Body, the call made on each key press, is measured before and after and no slower
- [x] `make check`, `make test` and the affected tests of `make test-ios` pass

## Comments

- `interface/markdown.bind` and `interface/item_id.bind`; the Markdown types and functions bind `penta_base::markdown` directly, no mirrors. `first_match` (Search) and the Item ID functions have small adapters in `markdown.rs` and `item_id.rs`. `uniffi` declares none of them.
- Ranges are the core's, unchanged; the Swift tests around emoji and combining marks (`MarkdownStylerTests`, `TitleFormattingTests`) pass.
- Parsing a 214,000-unit Body (`parseDescription`, best of 15, Mac, temporary test): 43.4 ms with `uniffi`, 13.1 ms with ours.
- `make check`, `make test` and the Markdown, Notes and Tasks tests of `make test-ios` pass. The web Docker CGI test was skipped (Docker not running).
