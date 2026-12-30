# 36: Drawing files and colors use our web bindings

Spec: .scratch/zero-dependencies/spec.md
**ADRs:** ADR-0014, ADR-0016

**What to build:** Everything about Drawings outside the Editor goes through the generated bindings in the web app: Image Files, Disk Files, Item IDs, the palette and dark mode colors.

**Blocked by:** 31

**Status:** in-review

- [x] These functions and their types move; their `wasm-bindgen` declarations are gone, except types the Editor still shares, which are marked for ticket 37
- [x] Large Drawings and PNGs cross with no more copies than today
- [x] `make check` and `make web-test-browser` pass

## Comments

- Drawing files, Image Files, Disk Files, the palette and dark mode colors are on the generator (`drawing_files.bind`, `drawing_colors.bind`); their `wasm-bindgen` declarations are gone. Item IDs and importing images were done by tickets 32 and 33.
- Nothing the Editor shares was left behind: `ColorKind` only served the palette. The generated `DiskExchange` and `EmbeddedDrawing` replace the hand-written TS shapes.
- Bytes are borrowed from the buffer, and the getters that cloned them are gone, so Drawings and PNGs cross with fewer copies than before.
- Tests: `make check` (web CGI test skipped, Docker not running) and `make web-test-browser` pass.
