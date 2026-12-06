# 02: Tracer: Priority Shortcuts when creating a Task (Apple)

Spec: .scratch/quick-add/spec.md
**ADRs:** ADR-0001, ADR-0017

**What to build:** In the New Task and New Subtask sheets, the Title field is Quick Add: typing `Fix login p1` highlights `p1` with an accent-tinted background once the cursor leaves the word, and adding creates the Task "Fix login" at P1. Only lowercase `p1`–`p4` as whole words count; the last one in the text wins and earlier ones stay plain text in the Title. A text of Shortcuts only is refused like an empty Title.

**Blocked by:** None (can start immediately)

**Status:** done

- [x] `penta-tasks` has a Quick Add module with no I/O: start empty, replace a range with text, move the cursor, and read the text, highlighted Shortcuts (range and meaning), Title, Priority and Tags
- [x] Matching, last-Priority-wins, Title cleanup (Shortcuts removed, whitespace collapsed, trimmed), line breaks turned into spaces, and the cursor rule (not highlighted under the cursor, but counted) are tested through its interface
- [x] Positions cross the interface in UTF-16 code units, tested with non-ASCII text before a Shortcut
- [x] Store create and create Subtask take a Priority and Tags as well as the Title, in one write with one `created` History entry, new Tags added to the Tags file (tested)
- [x] The UniFFI bindings expose Quick Add and the extended create
- [x] The Apple sheets use a one-line `TextEditor` on an `AttributedString` with the highlight; Return adds the Task
- [x] Model tests check that the sheets pass Quick Add's Title and Priority to the store
- [x] Checked by eye with `make screenshot` in light and Dark mode
- [x] `make check` passes
