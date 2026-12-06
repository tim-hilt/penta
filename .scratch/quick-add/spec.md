# Quick Add: Priority and Tag Shortcuts in a Task's Title

Status: ready-for-agent
**ADRs:** ADR-0001, ADR-0014, ADR-0017, ADR-0023

## Problem Statement

Creating a Task asks only for a Title and a Description. Giving it a Priority or Tags means opening it again and using the picker and the Tag field, so capturing a Task with its context takes several steps. In Todoist the user types `Fix login p1 @bug` and is done.

## Solution

The Title field becomes **Quick Add**, in the New Task, New Subtask and edit sheets. While typing, **Shortcuts** are picked out and highlighted with an accent tint: `p1` to `p4` set the Priority, and `@tag` adds a Tag. Typing `@` opens a list of matching Tags in their Tag Color, with a "Create Tag" row. Highlighted text doesn't become part of the Title. Tapping or clicking a highlight **Ignores** it, and it stays in the Title as plain text. When creating, the Shortcuts apply when the Task is added. When editing, they apply when the Title is committed. Text already in a saved Title is never read as a Shortcut unless the user edits it.

## User Stories

### Where Quick Add works

1. As a user, I want Quick Add in the Title field of the New Task sheet, so that I can capture a Task with its Priority and Tags in one line.
2. As a user, I want Quick Add when adding a Subtask too, so that Subtasks are captured just as fast.
3. As a user, I want Quick Add in the Title field when editing a Task, so that I can add a Tag or change the Priority without leaving the keyboard.
4. As a user, I want the Description to stay plain text, so that I can write `p1` or `@someone` in it freely.
5. As a user, I want Quick Add on the Mac, iPad, iPhone and web alike, so that it works the same everywhere.

### Priority Shortcuts

6. As a user, I want typing `p1`, `p2`, `p3` or `p4` as a word to set the Priority, so that I don't need the picker.
7. As a user, I want only the whole word to count, so that `top1`, `p1x` or `p5` stay part of the Title.
8. As a user, I want `P1` (uppercase) to stay plain text, so that a Title can name things like "P1 meeting".
9. As a user, I want the last Priority Shortcut in the text to win when there are several, so that typing a correction later in the line just works.
10. As a user, I want an earlier, losing Priority Shortcut to lose its highlight and stay in the Title, so that what's highlighted is exactly what gets applied.
11. As a user, I want a Task created without a Priority Shortcut to start at P4, so that the default stays as it was.

### Tag Shortcuts

12. As a user, I want typing `@` followed by a Tag to add that Tag, so that tagging happens while I type.
13. As a user, I want `@` to start a Shortcut only at the beginning of a word, so that `me@mail.com` stays in the Title.
14. As a user, I want a Tag Shortcut to run up to the next whitespace, so that `@work/project-x` is one Tag.
15. As a user, I want `@` followed by something that isn't a valid Tag (such as `@Work`) to stay plain text, so that no invalid Tag is created.
16. As a user, I want a Tag that doesn't exist yet to be created when the Task is saved, so that tagging never stops me.
17. As a user, I want several Tag Shortcuts to all apply, so that I can add many Tags at once.
18. As a user, I want the same Tag typed twice to be added once, with both highlighted, so that repeating myself does no harm.

### The resulting Title

19. As a user, I want highlighted Shortcuts left out of the Title, so that `Fix login p1 @bug` becomes "Fix login".
20. As a user, I want the gaps left by Shortcuts collapsed into single spaces and the ends trimmed, so that `Call @mom p1 about rent` becomes "Call about rent".
21. As a user, I want text made only of Shortcuts refused like an empty Title, so that every Task still says what it is.
22. As a user, I want the Title kept to one line, with pasted line breaks turned into spaces, so that lists stay tidy.

### Highlighting

23. As a user, I want every Shortcut drawn with the same accent-tinted background, so that I see at a glance what will be applied.
24. As a user, I want a Shortcut highlighted only once the cursor has left its word, so that half-typed words don't flash.
25. As a user, I want a Shortcut still under the cursor to apply anyway when I add or commit, so that I don't have to type a trailing space.
26. As a user, I want Shortcuts in pasted text picked out like typed ones, so that pasting `Fix login @bug p2` works.
27. As a user, I want the highlight to look right in light and Dark mode, so that it reads well in both.

### Ignore

28. As a user, I want tapping or clicking a highlighted Shortcut to Ignore it, so that `p1` can stay in the Title when I mean it literally.
29. As a user, I want an Ignored Shortcut to stay plain while I type elsewhere in the field, so that my choice holds.
30. As a user, I want editing inside an Ignored Shortcut to clear the Ignore, so that what I type again is read again.
31. As a user, I want deleting an Ignored Shortcut and typing it again to make it a Shortcut again, so that Ignore never surprises me later.
32. As a VoiceOver user, I want each Shortcut read with its meaning ("p1, Priority 1", "@bug, Tag bug"), so that I know what will be applied.
33. As a VoiceOver user, I want an "Ignore" accessibility action on each Shortcut, so that I don't have to hit the highlight precisely.

### Tag suggestions

34. As a user, I want a list of matching Tags while the cursor is in an `@` word, so that I reuse Tags instead of making near-duplicates.
35. As a user, I want `@` alone to list all known Tags, so that I can browse them.
36. As a user, I want Tags that start with what I typed listed first, then Tags that contain it anywhere, so that the likeliest match is on top.
37. As a user, I want each suggested Tag shown in its Tag Color with a Tag icon, so that the list matches how Tags look elsewhere.
38. As a user, I want Tags no Item carries any more suggested too, so that old Tags can still be reused.
39. As a user, I want a "Create Tag 'x'" row last when what I typed is a valid Tag that doesn't exist yet, so that I see a new Tag will be made.
40. As a user, I want no "Create Tag" row when the Tag already exists or what I typed isn't a valid Tag, so that the list never offers something wrong.
41. As a user, I want Tags the Task already has, or that are already typed as Shortcuts, left out of the list, so that it only shows useful choices.
42. As a user, I want picking a suggestion to complete the word to `@tag ` with a trailing space, so that I can keep typing.
43. As a user with a keyboard, I want arrow keys to move through the list, and Return or Tab to pick, so that I don't need the pointer.
44. As a user with a keyboard, I want Escape to close the list, so that I can get it out of the way.
45. As a user, I want Return to pick the highlighted suggestion while the list is open, and the next Return to add or commit, so that picking never adds the Task by accident.
46. As a user, I want the same suggestion list in the edit sheet's Tag field, so that suggestions behave the same wherever I add Tags.
47. As a user, I want suggestions to appear instantly however many Tasks I have, so that typing never lags.

### Editing a Task

48. As a user, I want text already in a saved Title to start Ignored when I open the Task, so that opening a Task never changes it.
49. As a user, I want editing inside such old text to clear the Ignore like anywhere else, so that changing `p1` to `p2` there applies P2.
50. As a user, I want Shortcuts in the edit sheet applied only on commit (Return, leaving the field, or closing the sheet), so that `@wo` isn't applied while I'm typing `@work`.
51. As a user, I want the save after a pause in typing to store the Title without the pending Shortcuts, so that Shortcut text never lands in the stored Title.
52. As a user, I want the Shortcut text to leave the field when it's applied, and the Priority picker and Tag list to update, so that I see what happened.
53. As a user, I want a Tag Shortcut to add to the Task's Tags and never remove any, so that editing the Title can't lose a Tag.
54. As a user, I want a Priority Shortcut to replace the Task's Priority, so that I can re-prioritise from the Title.
55. As a user, I want changing the Priority picker to Ignore a pending Priority Shortcut, so that my last action wins.
56. As a user, I want a pending Priority Shortcut typed after using the picker to win at commit, so that my last action wins either way.

## Implementation Decisions

- **One deep module in `penta-tasks`: Quick Add.** It holds every Quick Add rule. The clients only draw the field, forward edits, cursor moves and taps, and render what it returns. It does no I/O.
- **Quick Add is a value the client keeps per Title field**, with these operations:
  - **start empty** (create) or **start from a saved Title** (edit), where every Shortcut-like part of the saved Title starts Ignored.
  - **replace a range with text** (typing, deleting, pasting). Ignores after the range shift, and an Ignore the range touches is cleared. Line breaks become spaces.
  - **move the cursor.**
  - **Ignore at a position**, and **Ignore the pending Priority** (for the picker).
  - **pick a suggestion**: replaces the `@` word with `@tag ` and moves the cursor after the space.
  - **read the state**: the text, the highlighted Shortcuts (range and meaning: Priority n or Tag t), the Title, the Priority (or none) and the Tags it would apply, and the suggestion query (or none) when the cursor is in an `@` word.
- **Ranges and positions cross the bindings in UTF-16 code units**, since Swift's text views and JavaScript both count that way. The core converts.
- **Matching rules** (exact, whole word separated by whitespace or the ends of the text):
  - Priority: `p1`–`p4`, lowercase only.
  - Tag: `@` at the start of a word, then the rest of the word, which must be a valid Tag as checked by `penta-base`.
  - The last Priority Shortcut by position wins. Earlier ones are plain text and aren't highlighted.
  - A Shortcut under the cursor isn't highlighted, but is part of the Title, Priority and Tags that the state reports.
- **Title**: the text minus every Shortcut (highlighted or under the cursor), with whitespace runs collapsed to one space and the ends trimmed. An empty result is refused by the store as today.
- **Tag suggestions in `penta-base`'s Tags**: a lookup taking a query and Tags to leave out. It returns the Tags starting with the query, sorted, then those containing it elsewhere, sorted, and whether to offer "Create Tag" (the query is a valid Tag, not known and not left out). An empty query lists every known Tag with no Create row. It replaces the prefix-only lookup, so the edit sheet's Tag field uses it too. The store exposes it as it exposes the prefix lookup today, reading only the Tags file (ADR-0023).
- **Store changes in `penta-tasks`**:
  - **create** and **create Subtask** take a Priority and Tags as well as the Title, and write them in one file write, with one `created` History entry. New Tags are added to the Tags file.
  - **Committing in the edit sheet** applies Title, Priority and added Tags in one write with one `updated`.
- **Bindings**: Quick Add and the suggestion lookup are exposed in `penta-bindings` (UniFFI) and in the hand-written wasm bindings (ADR-0014), beside the existing Tasks surface.
- **Apple field**: SwiftUI `TextEditor` bound to an `AttributedString`, limited to one line, with the accent-tinted background on the highlighted ranges. A tap inside a highlight Ignores it. Return submits, or picks a suggestion when the list is open. The suggestion list shows below the field like the existing Tag field's. A `UITextView`/`NSTextView` wrapper is the fallback only if `TextEditor` can't report taps or cursor positions. Each Shortcut gets an accessibility label with its meaning and an "Ignore" action.
- **Web field**: a `contenteditable` element with one line and no dependencies, with highlights as styled spans re-rendered from the Quick Add state while keeping the caret. The suggestion list matches the Apple one. Shortcuts get `aria` labels with their meaning, and Ignore is reachable as a button action.
- **Sheets**: the New Task and New Subtask sheets add the Task with Quick Add's Title, Priority and Tags. The edit sheet saves Quick Add's Title on the typing pause, and applies Shortcuts on commit (Return, focus loss, closing the sheet), then starts a new Quick Add from the saved Title. Changing the Priority picker calls "Ignore the pending Priority".

## Testing Decisions

- **Test through Quick Add's interface only**, in `penta-tasks`. Each test is a sequence of operations (replace, move cursor, Ignore, pick) followed by a check of the reported state. Cover:
  - each matching rule and non-match (`P1`, `p5`, `top1`, `me@mail.com`, `@Work`, `@a//b`)
  - the last Priority winning
  - Title cleanup and an all-Shortcut text
  - the cursor rule
  - Ignore surviving edits elsewhere and clearing on edits inside
  - start from a saved Title
  - pasted text with line breaks
  - picking a suggestion
  - Ignoring the pending Priority
  - UTF-16 positions with non-ASCII text (for example emoji before a Shortcut)
- **Tag suggestions** are tested in `penta-base` on a Tags value: the ordering, leaving out Tags, the Create row rules and the empty query. Prior art: the prefix lookup tests beside it.
- **Store**: create and create Subtask with a Priority and Tags (the file contents, a single History entry, new Tags in the Tags file), and the commit of an edit as one write. Prior art: the existing `penta-tasks` store tests on a temporary folder.
- **Rust tests live in the source files** (repo convention).
- **Apple and web**: thin model tests only (`TasksModelTests`, `TasksModel.test.ts`) that the sheets pass Quick Add's results to the store. No parsing tests in the clients. Check the field by eye with `make screenshot` in light and Dark mode.

## Out of Scope

- Due dates, recurrence and any other Shortcut (planning, Parent, Blocked by)
- A global Quick Add entry point (hotkey, floating field, share sheet)
- A keyboard way to Ignore a Shortcut
- Removing Tags through Quick Add
- Shortcuts in the Description
- Tinting Shortcuts by Priority color or Tag Color
- Uppercase or auto-lowercased Shortcuts

## Further Notes

- Build order: the `penta-base` suggestion lookup and the `penta-tasks` Quick Add and store changes, then the bindings, then the Apple create sheets, then the Apple edit sheet, then the web.
- Report the `.wasm` growth (raw and `gzip -9`) when web support lands, as in ADR-0016.
- Terms: Quick Add, Shortcut and Ignore are in the Tasks glossary.
