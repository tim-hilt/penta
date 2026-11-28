# 06: Quick Add when creating a Task (web)

Spec: .scratch/quick-add/spec.md
**ADRs:** ADR-0014, ADR-0016

**What to build:** The web New Task and New Subtask dialogs get the Quick Add Title field: Priority and Tag Shortcuts highlighted with the accent tint, the Tag suggestion list with keyboard support, and Ignore by click, all as on Apple. Adding creates the Task with the Shortcuts applied.

**Blocked by:** 01, 03, 04

**Status:** done

- [x] The wasm bindings expose Quick Add and the extended create
- [x] A one-line `contenteditable` field renders the highlights as styled spans from Quick Add's state and keeps the caret in place while typing and pasting
- [x] The suggestion list matches Apple's: Tag Colors, Create row, arrows, Return and Tab to pick, Escape to close, Return picking while open
- [x] Clicking a highlight Ignores it; Shortcuts have `aria` labels with their meaning and an accessible Ignore action
- [x] Model tests (vitest) check the Title, Priority and Tags passed to the store
- [x] The `.wasm` growth (raw and `gzip -9`) is reported in the commit or a comment here
- [x] `make check` passes

`.wasm` growth: 982,838 → 1,004,055 bytes (+21,217 raw); `gzip -9` 346,935 → 352,971 (+6,036).
