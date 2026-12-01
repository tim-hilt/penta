# 02: Web: creation and navigation Commands

Spec: ../spec.md
**ADRs:** ADR-0014, ADR-0017, ADR-0023

**Status:** done

**Blocked by:** 01

**What to build:** Commands join the list, at most three matching ones first: New Task, New Note, New Drawing, Save Bookmark, Go to each Context, Settings. The field is the Quick Add field: New Task adds the typed text with its Priority and Tags, in place, without switching Context, and shows a short confirmation. ⌘Return always adds the text as a Task; when nothing matches, "New Task '<text>'" is the first row. New Note and New Drawing open the new Item with the typed text as Title or name. Save Bookmark Saves the typed Address, or the clipboard's when it holds one.

- [x] Core tests: the three-Command cap, "New Task '<text>'" when nothing matches, Save Bookmark first for a valid Address and for a clipboard Address
- [x] Shortcuts highlighted in the field; tapping one Ignores it, as in the New Task sheet
- [x] ⌘Return adds a Task from any selection; the menu closes, the Context stays, a confirmation shows
- [x] New Task with an empty field opens the New Task sheet in Tasks
- [x] New Note / New Drawing open the new Item named from the typed text
- [x] Saving an Address already Saved opens its Bookmark
- [x] Go to Context and Settings Commands work
- [x] Model tests (prior art: `TasksModel.test.ts`) that each Command kind is run right
- [x] make check passes

## Comments

- Review: a creation Command found by its name no longer takes that name as its text (typing `new` and picking New Task added a Task "new"). It acts as with an empty field. The typed text goes to "New Task/Note/Drawing '<text>'", the rows shown when nothing matches.
