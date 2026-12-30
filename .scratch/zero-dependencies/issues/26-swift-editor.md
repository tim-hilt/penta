# 26: The Editor uses our Swift bindings

Spec: .scratch/zero-dependencies/spec.md
**ADRs:** ADR-0007, ADR-0017

**What to build:** Drawing on the Canvas goes through the generated bindings; geometry keeps its zero-copy path.

**Blocked by:** 18, 25

**Status:** in-review

- [x] The Editor, its input, Tool and Properties types, the text measurer callback and Geometry move; the `uniffi` declarations and mirrors, and what ticket 25 left, are gone
- [x] Geometry is still read from raw buffers without copying; how long a buffer is valid is stated in the interface and holds
- [x] The calls made on every input event and frame don't allocate for numbers and plain enums, and are measured against `uniffi`'s: no slower
- [x] Renderer reference images are unchanged, and drawing with the 5,000-Element Benchmark Scene is tested on the simulator; frame rates on a Device are left to ticket 41
- [x] `make bench` shows no regression; `make sizes` is recorded under Comments; it may grow only by what two binding runtimes side by side cost, which is noted and gone by ticket 28
- [x] `make check`, `make test` and the affected tests of `make test-ios` pass

## Comments

- The Editor, `PointerEvent` and the other input, `Tool`, `Properties`, `TextEditor`, the `TextMeasurer` callback and Geometry are on the generator (`drawing_editor.bind`); their `uniffi` declarations and mirrors are gone. The `Shortcut*` types, `DrawingFileError` and their conversions in `KeyboardShortcuts.swift` are gone: `Shortcut` and `LoadError` use the Editor's types. Only Cloud Backing is still `uniffi` (ticket 27). The Swift callers needed no change.
- Geometry stays an object of counts and addresses (`u64`, no buffer); its interface says an address is valid exactly as long as the client holds the object, and the buffers never change, which the tests of the buffers read in place rely on.
- New in the generator: an enum without fields crosses as a number (the `u32` index of its variant, the raw value of the Swift enum), as parameter or result, so `setTool`, `tool`, `cursor`, and every call of numbers and such enums allocate nothing. A variant may now be a word that only Rust reserves (`Move`). `make bindings-test` checks that Rust allocates nothing for such calls.
- `make bindings-bench` has a case for numbers and enums, 200,000 calls: `uniffi` 98 ms, ours 0.4 ms; the others are as before (0.20, 0.08, 0.75, 0.79, 0.97, 0.11). `make bench` shows no regression.
- `make sizes`, against ticket 24 (ticket 25 recorded none): Mac executable 6,413,784 (−34,064), Mac Share extension 1,179,304 (+33,344), iOS executable 6,392,320 (−33,920), iOS Share extension 1,175,504 (+16,736), iOS `.ipa` 3,876,517 (−3,841), web `.wasm` 1,671,785 (±0), JavaScript 396,928 (±0). The Share extension compiles all of the generated Swift, now with the Editor's types; both runtimes go with ticket 28.
- Tests: `make check` (web CGI test skipped, Docker not running) and `make test` pass. On the iOS simulator the Canvas renderer (with the 5,000-Element Benchmark Scene: one added Element rebuilds one), reference image, Geometry buffers, bindings, shortcuts, text, image, fill, Navigation, PNG export and properties tests pass; the reference images are unchanged.
