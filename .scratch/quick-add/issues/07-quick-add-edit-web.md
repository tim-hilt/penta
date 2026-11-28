# 07: Quick Add in the edit dialog (web)

Spec: .scratch/quick-add/spec.md
**ADRs:** ADR-0014

**What to build:** The web edit dialog's Title field is Quick Add, with the same behaviour as the Apple edit sheet: saved text starts Ignored, the pause-save stores the Title without pending Shortcuts, Shortcuts apply on commit (Enter, blur, closing the dialog) adding Tags and replacing the Priority, and changing the Priority control Ignores a pending Priority Shortcut.

**Blocked by:** 05, 06

**Status:** done

- [x] The wasm bindings expose starting from a saved Title, Ignoring the pending Priority and the commit write
- [x] The edit dialog behaves as described
- [x] Model tests (vitest) cover commit and the Priority control overriding a pending Priority Shortcut
- [x] `make check` passes
