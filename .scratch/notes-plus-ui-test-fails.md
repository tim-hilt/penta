# Opening a Note without a tap fails in UI tests

Status: needs-triage

On HEAD `74df9f3a` (iPhone 15 Pro simulator), without local changes, the app crashes or `note-body` doesn't appear within 5 s:

- `pentaUITests/NotesUITests/testThePlusOpensANewNote` (after tapping `add-note`)
- `pentaUITests/CommandMenuUITests/testCommandFInTheNotesListOpensTheMenuThatFindsANoteByItsBody` (after Return in the Command Menu; the app crashed)

`testANoteOpensByTapping` passes, so pushing the editor by a tap works.
