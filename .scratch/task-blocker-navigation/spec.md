# Tasks: autosave and opening Blockers

Status: ready-for-agent
**ADRs:** ADR-0001, ADR-0018, ADR-0021

## Problem Statement

In a Task's edit view, the Blocked by section lists its Blockers, but tapping one does nothing on Apple devices. On the web, clicking the chip removes the Blocker instead. To look at what holds a Task up, the user has to close the view, find the Blocker in the Active list or the Backlog, and open it. Then they can't get back to where they were.

Editing also follows an explicit Save or Cancel on macOS and the web, but saves on close on iOS. A cycle in Blocked by is refused only once the user saves.

## Solution

The Task edit view saves as the user goes. Text saves after a short pause in typing, and every other change saves right away. A single **Done** closes the view. The view can't be left while the Title is empty, and a hint under the Title says why. "Add Blocked by" only offers Tasks that wouldn't make Tasks wait on each other.

Tapping an Open Blocker opens its edit view on top of the current one. Back returns to the previous Task, and chains can be any depth. On Apple this is the native back button. On the web the dialog has a Back button, and browser Back also works. Done closes the whole stack. The list behind the view stays as it was.

## User Stories

### Autosave

1. As a user, I want changes to a Task's Title to save after I pause typing, so that I never lose an edit.
2. As a user, I want changes to the Description to save after I pause typing, so that I can write without pressing Save.
3. As a user, I want a pending text change saved when the field loses focus, so that switching fields never drops it.
4. As a user, I want a Priority change saved at once, so that the list behind reflects it immediately.
5. As a user, I want adding or removing a Tag saved at once, so that I don't have to confirm it.
6. As a user, I want adding or removing a Blocker saved at once, so that the lock in the list updates immediately.
7. As a user, I want a Tag I typed but didn't submit saved when it is valid and I leave the view, as Save does today, so that typing a Tag and leaving keeps it.
8. As a user, I want saving while I type not to write the Task files on every keystroke, so that Sync and History stay quiet.
9. As a macOS or web user, I want a single Done button instead of Save and Cancel, so that it's clear my edits are already kept.
10. As a macOS or web user, I want Esc to close the view like Done, so that I can leave from the keyboard.
11. As an iOS user, I want to swipe the sheet away to close it, as today, so that leaving stays native.

### Empty Title

12. As a user, I want the hint "A Task needs a Title." under the Title while it's empty, so that I know why I can't leave.
13. As a user, I want my other changes still saved while the Title is empty, so that clearing the Title to retype it loses nothing.
14. As a user, I want the last saved Title kept while the field is empty, so that a Task never has an empty Title.
15. As a user, I want Done disabled while the Title is empty, so that I fill it in deliberately.
16. As a user, I want Esc to do nothing while the Title is empty, so that I can't leave by accident.
17. As an iOS user, I want swipe-to-dismiss disabled while the Title is empty, so that I can't close the sheet by accident.
18. As an Apple user, I want Back disabled while the Title is empty, so that I can't leave a Blocker with no Title.
19. As a web user, I want browser Back to keep the Task shown while its Title is empty, so that the browser can't get around the rule.
20. As a user, I want opening a Blocker refused while the Title is empty, so that every way out follows the same rule.

### Blocked by candidates

21. As a user, I want "Add Blocked by" to offer only Tasks that wouldn't make Tasks wait on each other, so that a choice is never refused after I make it.
22. As a user, I want it to still offer Open Tasks from both lists, but not the Task itself, its Parent, its Subtasks or its current Blockers, so that it works as it does today.
23. As a user, I want the "Add Blocked by" menu gone when nothing can be added, so that it never opens empty.

### Opening a Blocker

24. As a user, I want to tap an Open Blocker in the Blocked by section to open its edit view, so that I can see and change what holds my Task up.
25. As a user, I want a Closed Blocker shown struck through and not tappable, so that I only open Tasks that can be edited.
26. As a user, I want to open a Blocker's own Blocker, and so on to any depth, so that I can follow a chain to its start.
27. As an Apple user, I want the native back button, labelled with the previous Task, so that going back feels like the rest of the system.
28. As a web user, I want a Back button in the dialog, so that I can return without the browser's controls.
29. As a web user, I want browser Back to return to the previous Task, so that the browser history matches what I saw.
30. As a web user, I want each opened Blocker to have its own address, so that reloading or sharing the page shows that Task.
31. As a user, I want the previous Task to show its latest saved state when I go back, including a Blocker's new Title, so that nothing is out of date.
32. As a user, I want a Blocker I just added to be openable right away, so that I can go straight to it.
33. As a user, I want Done on any Task in the chain to close the whole stack, so that I don't have to step back through it.
34. As a web user, I want closing the dialog to return to the list's address, so that browser Forward doesn't reopen Tasks.
35. As a user, I want the list behind the view to stay where it was, even if a Blocker is on the other list, so that I return to what I was looking at.
36. As a web user, I want to click a Blocker chip's title to open it and its × to remove it, so that opening and removing don't get mixed up.
37. As a VoiceOver or keyboard user, I want "open" and "remove" as separate, labelled controls on each Open Blocker, so that I can tell them apart.

### Unchanged

38. As a user, I want New Task and New Subtask to keep their explicit Add, so that nothing is created until I confirm a Title. *(The New Subtask part is superseded by `.scratch/subtasks-in-sheet/spec.md`.)*

## Implementation Decisions

- **Vocabulary.** The glossary now has **Blocker** ("A Task another is Blocked by"). "open" stays an ordinary verb meaning "show the edit view"; capitalised **Open** stays the Task state. The words "dependency" and "prerequisite" are avoided.
- **Blocker candidates move into the Rust core** (ADR-0001). The Tasks store gets one query: the Tasks a given Task could be Blocked by. These are Open Tasks from both lists that are not the Task, its Parent, its Subtasks or a current Blocker, and that wouldn't close a loop. Both clients' `blockerCandidates` call it through the Apple bindings and the wasm bindings, instead of each filtering on its own. The loop check reuses the logic that already refuses `addBlocker`, so the two can't disagree. `addBlocker` keeps refusing as a safety net, and its typed errors stay.
- **Saving in the model.** Each client's `TasksModel` gains one entry point that saves a Task's edit: it takes the whole edit and leaves the Title as it was when the Title is empty. Tags and Blocked by changes go through the existing `edit`/`setBlockedBy` paths immediately. Debouncing text is a view concern, at about 0.5 s and flushed when focus is lost and when the view is left.
- **Edit view stack.** The model's single `editing` Task becomes a stack of Task IDs: the bottom one is the Task opened from the list, and each opened Blocker is pushed on top. The model offers `openBlocker(id)` (refused when the Blocker is Closed or the Task on top has an empty Title), `back()` and `closeAll()`. Opening a Blocker never changes `planning`, so the list behind stays. `open(id:)` from a link or address still resets the stack to that one Task and shows its list, as today.
- **Apple.** The edit sheet's existing `NavigationStack` is bound to the model's stack. Open Blockers are navigation rows and Closed ones are plain text. Remove stays a separate button.
  - **iOS:** the sheet has `interactiveDismissDisabled` while the Title is empty.
  - **iOS and macOS:** the back button is hidden or disabled while the Title is empty.
  - **macOS:** the toolbar has a single Done, which is the confirmation action.
- **Web.**
  - **Addresses:** each opened Blocker pushes a history entry for its Task address (ADR-0018), and Back pops it. Through `TaskPlaces`, closing the dialog goes back to the list's address before the first Task was opened, so no Task entries are left ahead in history.
  - **Empty Title:** a `popstate` that arrives while the Title is empty pushes the Task's address again. The dialog's `cancel` event (Esc) is prevented while the Title is empty.
  - **Chips:** each Blocker chip becomes two controls, a title button that opens the Blocker and a × button that removes it. Closed chips have no open button.
- **The cycle hint goes away.** "That would make Tasks wait on each other." is removed from both clients because the candidates can no longer produce a cycle.
- **Order of work.** Autosave comes first and opening Blockers builds on it. Saving on every move makes the stack only a way of browsing, with no drafts kept on it.

## Testing Decisions

- Tests check behaviour seen through a module's public interface, not how it's built.
- **Rust core (the main seam):** tests of the new candidates query live in the Tasks store's source file, beside the existing Blocked by tests. They cover leaving out a Task that would close a direct or longer loop, the Task itself, its Parent, its Subtasks, current Blockers and Closed Tasks, and including Open Tasks of both lists.
- **TasksModel, web (Vitest) and Apple (Swift Testing):** tests extend the existing "Blocked by" and "opening a Task by its id" groups. They cover:
  - saving an edit with an empty Title keeps the old Title and saves the rest;
  - `openBlocker` pushes, `back` pops, and `closeAll` empties the stack;
  - opening is refused for a Closed Blocker and for an empty Title on top;
  - `planning` is left unchanged when a Blocker is on the other list;
  - the Task shown after Back has its latest saved state;
  - candidates come from the core, with no loops.
- **Views:** checked by eye. Use `make screenshot` on Apple, and the playwright-cli skill against the dev server on the web, for chips, Back and the empty-Title hint. View code stays thin enough that the model tests cover the logic.

## Out of Scope

- A "Blocks" section listing the Tasks that a Task blocks (the reverse direction).
- Autosave or a stack in the New Task and New Subtask views.
- Opening Closed Tasks, read-only or otherwise.
- Saving a draft that is still waiting on its debounce when the app is quit or killed. The last saved state stays.

## Further Notes

- Builds on `.scratch/tasks/` issue 08 (Blocked by) and issues 11 and 14 (Task addresses on Apple and the web).
- Changing the saving behaviour needs no ADR, because it is easy to reverse.
