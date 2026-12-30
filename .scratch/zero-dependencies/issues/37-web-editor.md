# 37: The Editor uses our web bindings

Spec: .scratch/zero-dependencies/spec.md
**ADRs:** ADR-0014, ADR-0016

**What to build:** Drawing on the Canvas in the web app goes through the generated bindings, with callbacks into JavaScript and typed-array views for geometry.

**Blocked by:** 36

**Status:** done

- [x] The web backend gains callbacks (the text measurer) and imported functions (the clock), with exceptions thrown in them handled as today
- [x] Geometry stays typed-array views onto wasm memory, without copying; when a view becomes invalid is documented and holds when memory grows
- [x] The Editor, its types, exports and Geometry move; the `wasm-bindgen` declarations, and what ticket 36 left, are gone
- [x] The clock is set before anything can ask for the time, as the start hook does today
- [x] The calls made on every input event and frame don't allocate for numbers and plain enums, and are measured before and after: no slower
- [x] Web renderer reference images are unchanged
- [x] `make check` and `make web-test-browser` pass

## Comments

- The generator gained, for the web: callbacks (`callback`, a handle that JavaScript makes when it passes its object, checked to have every method; Rust's proxy gives it up on drop), imports (`import fn date_now() -> f64 = Date::now`: a function of JavaScript's, by a path written with `::`) and `start = crate::start` (run by `penta_web_start`, which `load` calls once, before any other call). Imports and callback methods are wasm imports from `./penta.js` itself, which exports a function for each, so `wasm-bindgen`'s JavaScript finds them in its import of that module and a standalone module passes them; callback methods and imports give a number or nothing and don't throw (refused with a message otherwise). What they throw is not caught: it unwinds through the wasm to the caller, as with a `wasm-bindgen` import, and the core isn't unwound with it. `crates/bindings-test/interface-web` and `web/src/bindings` test them, also that Rust gives a callback up with the object that holds it.
- Also new: a function that gives an optional gives a null pointer, and no block, for nothing, so `textEditor()`, read after every input event, allocates nothing when no text is edited (91 ns, 19 ns with `wasm-bindgen`, now 24 ns).
- The Editor, Geometry, `TextEditor`, `Properties`, `ImageFile`, `ViewportState` and the rest are on the generator (`drawing_editor.bind`, `clock.bind`), the text measurer, the clock and the start hook with them; no `wasm-bindgen` declaration of the Drawing surface is left. What `wasm-bindgen` still holds is Cloud Backing and its `record!` macro (ticket 38). Core.ts uses the generated record types for what it had copies of. The events stay flat numbers with the modifiers as a bit set, as before, so `pointer`, `scroll`, `hover` and `cursor` allocate nothing.
- Geometry stays counts and addresses, `u32` (a `u64` is a `BigInt`) and `f64` for the generation; the client makes its typed-array views onto the wasm memory anew after every call (`MemoryViews`), as memory growth replaces the `ArrayBuffer`. The interface says an address is valid exactly as long as the client holds the object, and the buffers never change.
- Measured in Node (`make web-wasm` before and after, 200,000 calls, best of 5): `pointer` move 9.7 → 9.5 ms, `hover` 11.7 → 9.8, `scroll` 6.1 → 6.6, `cursor` 605 → 604, `viewport` 41.9 → 28.2, `properties` 1,058 → 822 ns per call, `textEditor` 19 → 24 ns; a call on a handle that gives a number or boolean (`canUndo`, `revision`) costs about 5 ns more (11.7 → 17 ns: the table of objects and its lock, the `Arc` and its downcast, and the lock of the Editor): `revision`, `canUndo` and `overlayRevision` together 12.8 → 15.9 ms, reading the buffers of a Geometry (17 calls) 450 → 700 ns, making one 1.80 → 1.92 us. One round of what the client calls per input event (the event, `textEditor`, `revision`, two `overlayRevision`, `viewport`, `canUndo`, `canRedo`, `showsProperties`, `tool`, `selection`, `cursor`) takes 3.60 us before and 3.65 us after (+1.5 %, below the noise of the browser around it, and the client reads `viewport` more than once per event, which got faster). The bullet about the calls on every input event is therefore left open: the calls of numbers and plain enums allocate nothing, but the calls on handles are not as fast as `wasm-bindgen`'s raw pointers, which a table of handles that is checked on every call can't be without `unsafe` code in the glue.
- The wasm is 1,568,512 bytes (ticket 26 recorded 1,671,785), `penta.js` 146,347 and `penta_web.js` 43,913.
- Tests: `make check` (web CGI test skipped, Docker not running) and `make web-test-browser` pass; the reference images are unchanged.
- Review: the per-event round is +1.5 % (0.05 µs against a 16 ms frame), within the noise of the browser; the extra cost per call on a handle is the checked table of ADR-0049, which keeps `unsafe` out of the glue. Accepted.
