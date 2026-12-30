# 21: Tasks use our Swift bindings

Spec: .scratch/zero-dependencies/spec.md
**ADRs:** ADR-0007, ADR-0017

**What to build:** Tasks, Filters, Quick Add and renaming a Tag go through the generated bindings.

**Blocked by:** 17, 19, 20

**Status:** in-review

- [x] All of Tasks moves, including renaming a Tag across Tasks, Notes and Bookmarks, which now takes the stores directly; the `uniffi` declarations and mirrors are gone
- [x] The bridge remains only for the Command Menu
- [x] Listing 1,000 Tasks from Swift is measured before and after and no slower
- [x] `make bench` shows no regression; `make sizes` is recorded under Comments; it may grow only by what two binding runtimes side by side cost, which is noted and gone by ticket 28
- [x] `make check`, `make test` and the affected tests of `make test-ios` pass

## Comments

- `interface/tasks.bind`; `crates/bindings/src/tasks.rs` keeps only what the interface adds (`ListedTask`, `ListedGroup`, the Query check, `TaskStore` and `TaskQuickAdd` over the core's, errors as `Failed { message }` and the like). `uniffi` declares none of Tasks; the core's `Day`, `Due`, `Now`, `Filter`, `FilterSort`, … are bound directly, no mirrors. `rename_tag(tasks, notes, bookmarks, old, new)` takes the three stores themselves.
- The generator got what Tasks needed: tuple variants (`Priority(Direction)`, as the core has them; `bindings-test` round-trips them) and fields named like a keyword of the format (`Filter.error`). The interface has no default arguments, so `create` and `createSubtask` take `due` and `description`; `TaskStore` has `create(title:priority:tags:)` and `createSubtask(parent:title:priority:tags:)` for those without.
- The bridge remains for the Command Menu: `CommandSearch.start` takes the handles of the Task, Note and Bookmark stores and of the Quick Add field; `CommandSearch.start(tasks:notes:bookmarks:opened:field:)` in Swift passes them, so callers are as before.
- Listing 1,000 Tasks from Swift (`store.tasks()`, best of 30, Mac, release core): 7.7 ms before, 2.9 ms after.
- `make bench` (`make bindings-bench`: 0.25, 0.08, 0.82, 0.75, 0.96, 0.11) shows no regression. `make sizes`, against before: Mac executable 6,497,912 (−33,488), Mac Share extension 1,112,680 (+33,360), iOS executable 6,443,088 (−49,584), iOS Share extension 1,125,680 (+33,168), iOS `.ipa` 3,887,857 (−4,367), web `.wasm` 1,671,785 (±0), JavaScript 396,928 (±0). The Share extension compiles all of the generated Swift, whose `Wire` conformances for the Tasks' types the linker keeps, where it stripped `uniffi`'s Swift of what the extension doesn't call; the runtime of `uniffi` goes with ticket 28, the conformances stay.
- Tests: `make check` (web CGI test skipped, Docker not running) and `make test` pass. On the iOS simulator the Tasks, Due, Command Menu, Open Items, Notes and Bookmarks Window, Context swipe and tabs, CLI mode, gesture and App views and navigation tests pass.
