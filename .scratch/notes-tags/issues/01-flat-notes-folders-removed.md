# 01: Flat Notes, Folders removed everywhere

Spec: .scratch/notes-tags/spec.md
**ADRs:** ADR-0029, ADR-0035

**Status:** in-review

**Blocked by:** None (can start immediately)

**What to build:** Notes have no Folders on any client. Each Note is `Notes/<id>.md` with its Images beside it, and every Note shows in one flat list, newest-changed first, on Apple and the web. Folders, Move and Delete a Folder disappear from the Notes store, the UniFFI and `penta-web` bindings, the Apple app (sidebar and Folder rows included) and the web app. Notes in a subdirectory of `Notes/` are ignored and never deleted. Creating a Note no longer takes a Folder. Search and Images work as before. Image reference counting covers all Notes.

- [x] Store tests: create and list flat, a Note in a subdirectory ignored, Images beside a flat Note, an Image released once no Body shows it
- [x] The Folder module, Folder operations and `FolderError` are gone from the store and both bindings
- [x] Apple: no Folder sidebar, Move or Delete a Folder; the split view keeps list and editor; model tests updated
- [x] Web: Folder dialogs, drag and rows gone; `NotesModel` tests updated
- [x] The Notes crate's module docs and the screenshot sample data mention no Folders
- [ ] `make screenshot` checked by eye on mac, ipad and iphone (ipad and iphone checked; mac refused: the screen was locked)
- [x] `make check` passes

**Notes:** the two web Sync tests of nested Folders were dropped (the store can't make Folders any more); `02-flat-sync.md` removes the engine's nested-path support. Tapping beside the rows no longer deselects (it chose the top-level Folder).
