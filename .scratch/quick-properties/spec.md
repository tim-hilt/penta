# Tasks: Quick Priority and Tags from a row

Status: ready-for-agent
**ADRs:** ADR-0001, ADR-0023, ADR-0027

## Problem Statement

Changing a Task's Priority or one of its Tags means opening its sheet, finding the field, changing it and closing the sheet again. That is slow for a small change, and while scanning a Filter the user loses their place in the list. A row's context menu offers only Reject, and the leading swipe edge is unused.

## Solution

A row's context menu (right click or long press) starts with the four Priorities as a horizontal palette of coloured circles, followed by "Tags…" and, after a divider, Reject. On iPhone and iPad, swiping a row in from the leading edge offers "Tags" as well, and a full swipe opens it straight away. "Tags…" opens a quick Tag picker: one tap adds or removes that Tag and closes the picker. Every change applies at once. Subtask rows in a Parent's sheet get the same menu and swipe.

## User Stories

1. As a user, I want to set a Task's Priority from its row's context menu, so that I don't have to open its sheet.
2. As a user, I want the four Priorities side by side in one row at the top of the menu, so that each is one tap away.
3. As a user, I want the Priorities shown as circles in the same colours as the row's circle, so that I recognise them at a glance.
4. As a user, I want the current Priority shown as selected in the palette, so that I can see what I'm changing from.
5. As a VoiceOver user, I want the circles read as "P1" to "P4", so that I know which Priority each one sets.
6. As a Mac user, I want the palette labelled "P1" to "P4" if menus can't show the colours, so that the choices stay clear.
7. As a user, I want "Tags…" in the row's context menu, so that I can change a Tag without opening the sheet.
8. As a user, I want Reject after a divider at the end of the menu, so that the destructive action stays apart from the quick edits.
9. As an iPhone or iPad user, I want to swipe a row in from the leading edge to reveal "Tags", so that I can tag a Task with one gesture.
10. As an iPhone or iPad user, I want a full leading swipe to open the Tag picker straight away, so that it's as quick as a full swipe to Reject.
11. As a user, I want one tap on a Tag in the quick picker to add it to the Task, so that tagging takes one tap.
12. As a user, I want one tap on a checked Tag to remove it, so that untagging is just as quick.
13. As a user, I want the quick picker to close after that one tap, so that I'm back in the list right away.
14. As a user, I want to search the quick picker's Tags, so that I can find one among many.
15. As a user, I want to create a Tag from the quick picker's search, which adds it to the Task and closes the picker, so that a new Tag costs no extra steps.
16. As a user, I want Cancel or swiping the picker down to change nothing, so that I can back out safely.
17. As an iPhone user, I want the quick picker as a large sheet, so that the list of Tags has room.
18. As an iPad or Mac user, I want the quick picker as a regular sheet, so that it looks like the app's other sheets.
19. As a web user, I want the quick picker as a dialog, so that it works like the web app's other pickers.
20. As a user, I want a Priority or Tag change saved at once, with no Done step, so that the quick edit really is quick.
21. As a user, I want a Task whose Tags no longer match the Query to leave the Filter with an animation, so that the list shows only what the Filter matches and I can see what happened.
22. As a user of a Sorted Filter, I want a Task whose Priority changed to move to its new place with an animation, so that the Sort stays true and I can follow the row.
23. As a user of a Grouped Filter, I want a Task to move to the Groups of its new Tags, so that the Groups stay true.
24. As a user, I want no context menu and no Tags swipe on a row whose Done is pending, so that I'm not offered edits to a Task that is about to be Deleted.
25. As a user, I want the same menu and leading swipe on Subtask rows in a Parent's sheet, so that Subtasks are as quick to change as Tasks in a list.
26. As a user editing a Parent, I want changing a Subtask from its row to leave the Parent's fields as they are, so that I don't lose edits I'm in the middle of.
27. As a web user, I want the Priority palette and "Tags…" in the row menu (right click or long press), so that I get the same quick edits without swipes.
28. As a user, I want the Tags row in a Task's own sheet to keep its multi-select picker with Done, so that I can still change several Tags at once there.
29. As a user on another Device, I want quick changes to Sync like any other edit, so that every Device shows the same Priority and Tags.

## Implementation Decisions

- **Vocabulary.** No new terms. Priority, Tag, Filter, Query, Sort, Group, Subtask and Parent cover the feature. The "quick Tag picker" and "Priority palette" are UI, not glossary terms.
- **No core change (ADR-0001).** The Tasks store's existing edit, which adds Tags and sets the Priority, together with its Tag removal, is enough.
- **Model entry points (both clients' `TasksModel`).**
  - `setPriority(task, priority)` sets only the Priority.
  - `toggleTag(task, tag)` adds the Tag if the Task lacks it and removes it otherwise. A new Tag joins the Tags file as in any edit (ADR-0023).
  - Both read the Task as saved now, not the row's possibly stale copy, and leave every other field as saved. They write nothing when nothing differs, so Sync isn't woken.
  - Neither touches the state of the edit stack, such as the empty-Title rule of the Task on top. Changing a Subtask from its row in the Parent's sheet therefore never disturbs the Parent's form.
  - An invalid Tag saves nothing and returns false, as `edit` does.
- **Priority palette (Apple).** A `Picker` styled `.palette` as the first entry of the row's `contextMenu`. Its options are four filled circles in the row-circle colours, each labelled "P1" to "P4" for accessibility, with the current Priority selected. If macOS menus draw the symbols in one colour only, the Mac shows the text labels instead; settle this by screenshot.
- **Menu order (all clients).** Priority palette, "Tags…", divider, Reject. A row whose Done is pending has no menu and no leading swipe.
- **Leading swipe (iOS and iPadOS only).** `swipeActions(edge: .leading)` with one "Tags" action, with full swipe allowed. The trailing Reject swipe is unchanged.
- **Quick Tag picker (Apple).** A single-toggle mode of the existing `TagPicker`, not a new view.
  - A tap on a Tag toggles it and closes the picker.
  - Creating a Tag from search adds it and closes the picker.
  - There is no Done button, and Cancel or swiping down changes nothing.
  - On iPhone it opens as a sheet at the large detent; elsewhere it is a regular sheet. From a Subtask row it opens on top of the Task sheet.
- **Quick Tag picker (web).** The same single-toggle mode of the existing pick-tags dialog.
- **Web row menu.** `RowMenu` gains an entry kind for a horizontal group of choices, used for the Priority palette, with each circle in its Priority colour and labelled "P1" to "P4". The Filter rows and the Subtask rows in the edit dialog both use it.
- **Subtask rows (Apple and web).** They get the same menu and leading swipe. This replaces story 30 of `.scratch/subtasks-in-sheet/spec.md`, and the "no context menu" comment beside the Subtask rows goes.
- **Animation.** A row leaving the Filter, changing Group or moving in a Sort animates like the list's other changes. A quick change has no toast and no Revert.

## Testing Decisions

- Test what the user sees through the model, not how the views are built.
- **TasksModel, Apple (Swift Testing) and web (Vitest):** the main seam. Extend the existing "Tags", "Sort", "Grouped Filter" and "Subtasks of a Task" groups. Cover:
  - setting a Priority, which keeps the Title, Description and Tags
  - adding and removing a Tag with `toggleTag`
  - a new Tag joining the known Tags
  - an invalid Tag saving nothing
  - nothing being written when nothing changes
  - a Task leaving the Filter once its Tags stop matching
  - a Task moving in a Sorted Filter
  - a Task changing Group
  - a Subtask changed while its Parent's form is open, with the Parent's unsaved Title left alone and the empty-Title rule unchanged
- **UI tests (TasksUITests):** set a Priority from the context menu, and toggle a Tag through "Tags…". The leading swipe is checked by a human on a device, since XCUITest swipes are unreliable here (see `.scratch/filters/issues/01`).
- **Web views:** a browser test for the `RowMenu` palette entry (keyboard and click), with `RowDrag.browser.test.ts` as prior art.
- **By eye:** `make screenshot SCREEN=tasks` for the rows on each Device. Use the playwright-cli skill against the dev server for the web menu and dialog.

## Out of Scope

- Multi-select and changing several Tasks at once (triage).
- Keyboard shortcuts for Priority or Tags on a row.
- Revert for quick changes.
- Swipe gestures on the web.
- Changing the Task sheet's own Tags row or Priority picker.
- Other properties in the menu, such as Blocked by or Title.

## Further Notes

- Todoist offers the same quick Priority row in its task context menu.
- If quick row actions turn out too slow for triaging a whole Filter, multi-select is the next step and would get its own spec.
