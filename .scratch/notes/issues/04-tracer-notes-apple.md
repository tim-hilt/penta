# 04: Tracer bullet: write and list top-level Notes on Apple

Spec: .scratch/notes/spec.md
**ADRs:** ADR-0017, ADR-0019, ADR-0021, ADR-0028, ADR-0030

**Status:** done

**Blocked by:** None (can start immediately)

**What to build:** A new `penta-notes` crate and its UniFFI bindings. The Notes tab replaces "Coming soon": a Notes list (newest `updated` first; rows show the Title formatted, or the Body's row preview, or "New Note") and an editor with a Title field (Inline formatting, raw while focused, ⌘B/⌘I/⌘E, no Quick Add) and the Body in Live Preview (`MarkdownEditor`, no Images yet). New Notes open with the Title focused. Edits save as typed. A Note left empty is discarded. Delete a Note by swipe, context menu or ⌫ on Mac, confirming when its Body isn't empty.

- [x] Store tests on a temporary folder: create, read, edit (sets `updated`), list order, discard if empty, Delete
- [x] Files are `Notes/<id>.md` with `id`, `title`, `updated` front matter and the Body as typed
- [x] Non-`.md` files, hidden entries and `.md` without `id` are skipped
- [x] `NotesModelTests` show the view calling the store
- [x] `make screenshot SCREEN=notes` added; checked on mac, ipad, iphone in light and Dark mode
- [x] `make check` passes
