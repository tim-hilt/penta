# 02: Autosave the Task edit view (Apple)

Spec: .scratch/task-blocker-navigation/spec.md
**ADRs:** none

**What to build:** On iPhone, iPad and Mac, editing a Task saves as the user goes: Title and Description after a short pause in typing (about 0.5 s) and when the field loses focus; Priority, Tags and Blocked by at once. On macOS a single Done replaces Save and Cancel, and Esc closes the view; on iOS swiping the sheet away closes it. While the Title is empty, "A Task needs a Title." shows under it, the rest still saves with the last saved Title kept, and the view can't be left: Done is disabled, Esc does nothing and swipe-to-dismiss is disabled. New Task and New Subtask stay as they are.

**Blocked by:** None (can start immediately)

**Status:** in-review

- [x] The TasksModel saves an edit with an empty Title by keeping the old Title and saving the rest (Swift Testing)
- [x] Text saves after a pause and on losing focus, not on every keystroke; pending text is flushed when the view is left
- [x] A valid Tag typed but not submitted is kept when the view is left, as Save did
- [x] Priority, Tag and Blocked by changes save at once and the list behind updates
- [x] macOS: a single Done (confirmation action); Esc closes
- [x] The hint "A Task needs a Title." shows while the Title is empty
- [x] While the Title is empty: Done is disabled, Esc does nothing, and swipe-to-dismiss is disabled on iOS
- [x] New Task and New Subtask keep Add (and Cancel on macOS)
- [ ] Checked by eye on mac and iphone (iPhone: the sheet seen in `TasksUITests` screenshots; the empty-Title hint and the Mac's Done and Esc still to check, as `make screenshot` can't open the sheet and the UI tests run on iOS only)
- [x] `make check` passes
