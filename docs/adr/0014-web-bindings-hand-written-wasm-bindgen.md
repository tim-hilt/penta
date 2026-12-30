# The web app binds the core through a crate of its own

The binding mechanism is superseded by ADR-0049: `wasm-bindgen` is gone, and the exports are generated from `crates/web/interface`. What stays is the shape below. The `web` profile strips the wasm itself (names, producers and custom sections), and the bundler minifies and tree-shakes the JavaScript.

The web app reaches the core through a new crate, `crates/web`, that wraps it with exports mirroring the Apple surface of `crates/bindings` (same names and shapes where the type system allows), so that the TS client can follow the Swift client closely. Element geometry bypasses the bindings as typed-array views onto wasm memory, as in ADR-0007; the TextMeasurer port becomes an imported JS function. `crates/web` depends on the core only, not on `crates/cloud` (amended by ADR-0016: it also depends on `crates/cloud` without its `native` feature, and on `crates/tasks`, whose store runs on files in memory that the client saves to OPFS).

## Considered Options

- **uniffi-bindgen-react-native (ubrn) on `crates/bindings`**: generated from the existing annotations, so the API would match Swift's exactly, but adds a generator, its runtime package and RustBuffer serialisation to every call; rejected to keep dependencies and bundle size low.
- **`wasm-bindgen`** (chosen first, replaced by ADR-0049): marshalled every string and list, at the cost of 4 crates and a CLI to install.
- **Raw `extern "C"` exports with hand-written TS glue**: a few KB smaller, but every string and list would be marshalled by hand (ADR-0049 generates that glue).

## Consequences

- Every change to the Apple surface that the web app needs is made twice, in `crates/bindings` and `crates/web`.
