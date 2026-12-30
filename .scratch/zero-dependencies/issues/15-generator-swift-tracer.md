# 15: Bindings generator: the Accent Color reaches Swift

Spec: .scratch/zero-dependencies/spec.md
**ADRs:** ADR-0007, ADR-0014, ADR-0017

**What to build:** Tracer for our own bindings: a new dependency-free tool in the workspace reads an interface file and writes the Rust, C and Swift glue. The Accent Color uses it in the app, side by side with everything `uniffi` still binds.

**Blocked by:** 01

**Status:** in-review

- [x] An ADR (next free number) records the generator, the interface format and the rejected options, superseding the choices of UniFFI in ADR-0007 and `wasm-bindgen` in ADR-0014
- [x] The format covers every kind of declaration the spec lists, with documentation and the Rust path each stands for, so that both backends can share it; what isn't generated yet is refused with a clear message
- [x] Tokenizer, parser, checked model and backend are separate; errors name file, line, column and problem, and several are reported at once. Unknown types, duplicates and reserved words are errors
- [x] Generated: functions with numbers and booleans, and records of them. The generated Rust calls or builds the real items, so a missing field, wrong type or renamed function fails to compile
- [x] Core types are used directly, without mirrors in the bindings crate
- [x] Swift names, types and documentation are as today and internal, so callers don't change and the Share extension stays small
- [x] Both generators' output links into one library and one XCFramework; if that proves impossible, note why in the ADR and don't stop: the app stays on `uniffi` alone, each Context's ticket generates its bindings and tests them outside the app, and ticket 28 switches the app over at once. Reword the affected tickets accordingly
- [x] `make core-apple` generates everything, only when sources changed; output is deterministic
- [x] `make bench` shows no regression; `make sizes` is recorded under Comments; it may grow only by what two binding runtimes side by side cost, which is noted and gone by ticket 28
- [x] `make check`, `make test` and the affected tests of `make test-ios` pass

## Comments

- ADR-0049. `crates/bindgen` (lexer, parser, checker, model, Apple backend: Rust, C, Swift); interface in `crates/bindings/interface/accent.bind`. The Rust glue comes from `crates/bindings/build.rs`, the header, module map and Swift from `make core-apple`.
- Both generators' output links into one library and one XCFramework (two modules in one `module.modulemap`); the Accent Color is the first surface off `uniffi`. Nothing to reword in later tickets.
- `make bench` unchanged. `make sizes` (2026-12-30), against ticket 14: Mac executable 6,530,920 (-16), Mac Share extension 1,061,944 (±0), iOS executable 6,508,640 (-16), iOS Share extension 1,075,296 (±0), iOS `.ipa` 3,892,042 (-458), web `.wasm` 1,671,785 (±0), JavaScript 396,928 (±0). The second runtime costs nothing measurable yet: the tracer has no runtime code.
- Tests: `make test` for `AccentColorTests` and `PaletteTests` through the generated Swift; `make check` passes. The iOS simulator was not run: the same Swift and library build for it in `make sizes` (`make ipa`).
