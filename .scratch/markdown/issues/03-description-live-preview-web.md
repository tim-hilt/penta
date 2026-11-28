# 03: Description Live Preview on the web

Spec: .scratch/markdown/spec.md
**ADRs:** ADR-0014, ADR-0028

**Status:** done

**Blocked by:** 02

**What to build:** The web dialogs' Description becomes a `contenteditable` element whose model is the Markdown string. It re-renders from parse a Description after each edit and restores the caret. The raw range shows markers, links open on click, rich text pastes as plain text, and it grows with its content.

- [x] Prefactor first: move the Quick Add field's caret and text-diff helpers into a module shared by both editors, made multi-line aware, with the existing tests passing
- [x] Editor in the New Task, New Subtask and edit dialogs
- [x] Browser test: typing keeps the caret, and moving the caret off a line renders it
- [x] Model test: the Description is saved unchanged
- [x] `make check` passes
