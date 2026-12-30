# 35: The Command Menu uses our web bindings

Spec: .scratch/zero-dependencies/spec.md
**ADRs:** ADR-0014, ADR-0016

**What to build:** The Command Menu in the web app goes through the generated bindings, and the temporary bridge for stores is gone.

**Blocked by:** 34

**Status:** in-review

- [x] All of the Command Menu moves; its `wasm-bindgen` declarations are gone
- [x] The bridge from ticket 31 and its tests are removed; no trace of it is left
- [x] `make check` and `make web-test-browser` pass

## Comments

- `crates/web/interface/command_menu.bind` mirrors the Apple one without Books; `CommandOpened` has `canKeep` in place of the `setDiskFiles` call. `CommandMenuModel` maps the core's rows and Contexts to its own shapes (`ImportBook` and Books rows are dropped).
- `bridgeHandle`, `crates/web/src/bridge.rs`, its declaration, tests and ADR-0049 sentence are gone. Rust tests of the web search added in `command_menu.rs`.
- `make check` and `make web-test-browser` pass; the Docker CGI test was skipped (Docker not running).
