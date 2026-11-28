# 03: Tag Shortcuts and the suggestion list when creating a Task (Apple)

Spec: .scratch/quick-add/spec.md
**ADRs:** ADR-0023

**What to build:** Typing `@bug` in the New Task or New Subtask sheet highlights it as a Tag Shortcut, and adding the Task adds the Tag, creating it if new. While the cursor is in an `@` word a list of Tags shows below the field, in their Tag Colors with a Tag icon, using the lookup from 01 and leaving out Tags already typed as Shortcuts. Picking one completes the word to `@tag `. Arrow keys move, Return and Tab pick, Escape closes; while the list is open Return picks instead of adding.

**Blocked by:** 01, 02

**Status:** done

- [x] Quick Add matches `@` at the start of a word, running to the next whitespace, only when the rest is a valid Tag; `me@mail.com`, `@Work` and `@a//b` stay plain (tested)
- [x] Several Tag Shortcuts all apply; a repeated Tag is added once and both stay highlighted (tested)
- [x] Quick Add reports the suggestion query when the cursor is in an `@` word, and picking a suggestion replaces the word with `@tag ` and moves the cursor after the space (tested)
- [x] The sheets add the Task with its Tags; new Tags appear in Manage Tags
- [x] The suggestion list works by touch, pointer and hardware keyboard as described
- [x] Model tests check the Tags passed to the store
- [x] Checked by eye with `make screenshot`
- [x] `make check` passes
