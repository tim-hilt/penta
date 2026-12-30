# 34: Tasks use our web bindings

Spec: .scratch/zero-dependencies/spec.md
**ADRs:** ADR-0014, ADR-0016

**What to build:** Tasks, Filters, Quick Add and renaming a Tag in the web app go through the generated bindings.

**Blocked by:** 32, 33

**Status:** in-review

- [x] All of Tasks moves, including renaming a Tag, which takes the stores directly; its `wasm-bindgen` declarations and needless `free()` calls are gone
- [x] Listing 1,000 Tasks from TypeScript is measured before and after and no slower
- [x] `make check` and `make web-test-browser` pass

## Comments

- `crates/web/interface/tasks.bind`; the web shapes stay (Due date as text, a Filter's Sort as key and direction, Relevance a number). `renameTag` takes the three stores; `TaskStore.folder()`/`textFiles()` are `tasksFolder`/`tasksTextFiles`. The `free()` calls on records are gone, those on `TaskQuickAdd` stay (an object). `CommandSearch` takes the Task store and Quick Add field through `bridgeHandle` until ticket 35.
- Listing 1,000 Tasks with every field read (`store.tasks()` and the model's conversion), Node, median of 100: 3.1 ms before, 1.7 ms after.
- Fix: the generator wrote parameters named `with` and `new` as they are, which isn't JavaScript; they get a `_` behind them now, with a test.
- `Due.test.ts` fails under a German locale (`Donnerstag`), without this change; `make check` sets none and passes. `make check` and `make web-test-browser` pass; the Docker CGI test was skipped (Docker not running).
