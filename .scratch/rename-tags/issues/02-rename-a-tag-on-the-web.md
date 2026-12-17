# 02: Rename a Tag on the web

Spec: ../spec.md
**ADRs:** ADR-0045

**Status:** ready-for-agent

**Blocked by:** 01

**What to build:** In the web app's Manage Tags page, each row has a **Rename** button. It opens a native `<dialog>` with an input filled with the Tag's name, following the Delete dialog. Forbidden characters are refused as you type, and the confirm button is disabled while the name is empty, invalid or unchanged. Confirming renames the Tag on every Task, as on Apple.

- [ ] The wasm-bindgen bindings offer the same single `rename_tag` call as UniFFI.
- [ ] `TasksModel` renames and refreshes, with tests in `TasksModel.test.ts`.
- [ ] Tests cover the dialog's disabled states and Cancel.
- [ ] `make check` passes.
