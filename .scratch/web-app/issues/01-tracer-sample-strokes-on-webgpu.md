# 01: Tracer: the sample Drawing's strokes on WebGPU

Spec: .scratch/web-app/spec.md
**ADRs:** ADR-0001, ADR-0007, ADR-0008, ADR-0009, ADR-0014, ADR-0015

**Blocked by:** None (can start immediately)

**Status:** done

**What to build:** Opening the web app's dev server with `?sample` shows the sample Drawing's strokes (outlines and lines; no fills yet) drawn with WebGPU, at the viewport the core reports, sized to the window and the device pixel ratio. A browser without WebGPU gets a page saying it is not supported and which browsers are. This sets up the whole pipeline that every later ticket builds on: the new wasm crate beside the bindings, the web app's folder with its tooling, the Node test seam against the real wasm, and the checks.

- [x] New crate wrapping the core with hand-written `wasm-bindgen` exports mirroring the UniFFI names: create an `Editor`, load and save a Scene, set the view size, read and set the viewport, read geometry. Depends on the core only, on nothing but `wasm-bindgen` (no `js-sys`/`web-sys`)
- [x] Geometry is read as typed-array views onto wasm memory in the record format the Swift `GeometryBuffers` mirrors; the TS mirror checks the record size and re-creates its views when wasm memory grows
- [x] Wasm built for `wasm32-unknown-unknown` with its own release profile (`opt-level = "z"`; the native apps keep theirs), then `wasm-bindgen --target web` with the CLI pinned to `Cargo.lock`'s version; a make target rebuilds it when the crates change
- [x] Web app folder beside the Apple client: Bun as package manager, bundler and HTML dev server; Vitest; oxlint and oxfmt; no UI framework
- [x] TS ports of the Swift `GeometryBuffers`, `PathFlattener` and `StrokeFlattener` (with dashes), keeping names and structure, with their Swift tests ported to Vitest on Node
- [x] A first Canvas renderer: the stroke shader ported from Metal to WGSL, clearing to the background colour the core reports
- [x] Node tests load the real wasm: a Scene round-trips with unknown properties kept, and geometry read through the views has the expected parts
- [x] `?sample` opens the sample Drawing in temporary storage
- [x] Unsupported page when `navigator.gpu` or an adapter is missing
- [x] `make check` runs, cheapest first: `oxfmt --check`, `oxlint`, the wasm build, `vitest run`, before the existing Rust steps as appropriate
- [x] `make screenshot DEVICE=web` builds, serves `?sample` and captures a PNG with Playwright's Chromium
- [x] AGENTS.md documents the web app's commands and validating it with the Chrome DevTools MCP
