# 03: Autosave the Task edit view (web)

Spec: .scratch/task-blocker-navigation/spec.md
**ADRs:** ADR-0018

**What to build:** In the web app the Task edit dialog saves as the user goes: Title and Description after a short pause in typing (about 0.5 s) and when the field loses focus; Priority, Tags and Blocked by at once. A single Done replaces Save and Cancel, and Esc closes the dialog. While the Title is empty, "A Task needs a Title." shows under it, the rest still saves with the last saved Title kept, and the dialog can't be left: Done is disabled and Esc does nothing. Leaving still leaves the Task's address. New Task and New Subtask stay as they are.

**Blocked by:** None (can start immediately)

**Status:** done

- [x] The TasksModel saves an edit with an empty Title by keeping the old Title and saving the rest (Vitest)
- [x] Text saves after a pause and on losing focus, not on every keystroke; pending text is flushed when the dialog closes
- [x] A valid Tag typed but not submitted is kept when the dialog closes, as Save did
- [x] Priority, Tag and Blocked by changes save at once and the list behind updates
- [x] A single Done; Esc closes
- [x] The hint "A Task needs a Title." shows while the Title is empty
- [x] While the Title is empty: Done is disabled and the dialog's `cancel` (Esc) is prevented
- [x] The edit-dialog helper used by New Task and New Subtask still offers Add and Cancel there
- [x] Checked by eye with the playwright-cli skill against the dev server
- [x] `make check` passes
