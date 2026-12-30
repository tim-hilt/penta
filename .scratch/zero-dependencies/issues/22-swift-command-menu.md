# 22: The Command Menu uses our Swift bindings

Spec: .scratch/zero-dependencies/spec.md
**ADRs:** ADR-0007, ADR-0017

**What to build:** The Command Menu goes through the generated bindings, and the temporary bridge for stores is gone.

**Blocked by:** 21

**Status:** in-review

- [x] All of the Command Menu moves; its `uniffi` declarations and mirrors are gone
- [x] The bridge from ticket 17 and its tests are removed; no trace of it is left
- [x] `make bench` shows no regression; `make sizes` is recorded under Comments; it may grow only by what two binding runtimes side by side cost, which is noted and gone by ticket 28
- [x] `make check`, `make test` and the affected tests of `make test-ios` pass

## Comments

- `interface/command_menu.bind`; `crates/bindings/src/command_menu.rs` keeps only what the interface adds (`CommandRow`, `CommandItem` with UTF-16 match and Priority 0 for none, `CommandRecent`, `CommandOpened`, `CommandSearch` over the stores, `CommandMenuError` as `Failed { message }`). The core's `Context`, `Appearance`, `Drawing`, `Book` and `Command` are bound directly, as `CommandContext`, `CommandAppearance`, `CommandDrawing`, `CommandBook` and `CommandAction`, no mirrors; `uniffi` declares none of the Command Menu. `CommandSearch.start` takes the stores and the field themselves.
- `CommandAction` has the core's tuple variants, so Swift writes `.newTask("x")`, `.goTo(.books)`, `.appearance(.dark)`.
- The bridge is gone: `bridge.rs` and its test, `Handled`/`withHandle` in the runtime and the generated classes, the reserved name, and the sentence in ADR-0049.
- `make bench` (`make bindings-bench`: 0.25, 0.08, 0.78, 0.68, 0.98, 0.11) shows no regression. `make sizes`, against ticket 21: Mac executable 6,497,896 (−16), Mac Share extension 1,112,856 (+176), iOS executable 6,443,072 (−16), iOS Share extension 1,125,856 (+176), iOS `.ipa` 3,892,986 (+5,129), web `.wasm` 1,671,785 (±0), JavaScript 396,928 (±0). The Share extension compiles all of the generated Swift; the runtime of `uniffi` goes with ticket 28.
- Tests: `make check` (web CGI test skipped, Docker not running) and `make test` pass. On the iOS simulator the Command Menu model, Command runner, Tasks model, Notes model and App views tests pass.
