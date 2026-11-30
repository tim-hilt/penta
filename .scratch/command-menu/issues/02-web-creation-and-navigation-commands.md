# 02: Web: creation and navigation Commands

Spec: ../spec.md
**ADRs:** ADR-0014, ADR-0017, ADR-0023

**Status:** ready-for-agent

**Blocked by:** 01

**What to build:** Commands join the list, at most three matching ones first: New Task, New Note, New Drawing, Save Bookmark, Go to each Context, Settings. The field is the Quick Add field: New Task adds the typed text with its Priority and Tags, in place, without switching Context, and shows a short confirmation. ⌘Return always adds the text as a Task; when nothing matches, "New Task '<text>'" is the first row. New Note and New Drawing open the new Item with the typed text as Title or name. Save Bookmark Saves the typed Address, or the clipboard's when it holds one.

- [ ] Core tests: the three-Command cap, "New Task '<text>'" when nothing matches, Save Bookmark first for a valid Address and for a clipboard Address
- [ ] Shortcuts highlighted in the field; tapping one Ignores it, as in the New Task sheet
- [ ] ⌘Return adds a Task from any selection; the menu closes, the Context stays, a confirmation shows
- [ ] New Task with an empty field opens the New Task sheet in Tasks
- [ ] New Note / New Drawing open the new Item named from the typed text
- [ ] Saving an Address already Saved opens its Bookmark
- [ ] Go to Context and Settings Commands work
- [ ] Model tests (prior art: `TasksModel.test.ts`) that each Command kind is run right
- [ ] make check passes
