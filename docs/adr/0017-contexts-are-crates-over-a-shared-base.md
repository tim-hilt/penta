# Contexts are crates over a shared base, with one bindings library

Amends ADR-0001 (one Rust core) and ADR-0009 (no dependencies).

Amended by ADR-0048: no crate may be external, so Search folds accents with the decomposition in `penta-base` instead of `unicode-normalization`.

Each Context's logic is its own crate (`penta-drawing`, `penta-books`). What they and `penta-cloud` share lives once in `penta-base`: the JSON reader and writer, base64, SHA-256, the clock and the random generator. `penta-base` has no dependencies, and `penta-drawing` depends only on it, so ADR-0009 holds for both (the Makefile checks it). `penta-bindings` stays the only bindings library and XCFramework, since two Rust static libraries can't be linked into one app.

## Considered Options

- **One crate for everything**: Contexts would depend on each other's internals.
- **A bindings library per Context**: duplicate runtime symbols when linked into one app.
- **Each crate keeps its own copies**: what the cloud crate did with SHA-256 and the `base64` crate.

## Consequences

- `penta-cloud` no longer depends on the `base64` crate; the wasm build shrank by 184 bytes.
- Search's matching is the crate `penta-search`, shared by `penta-notes` and `penta-bookmarks`. It depends only on `penta-base`, whose `unicode` module decomposes text and knows combining marks, to fold accents.
