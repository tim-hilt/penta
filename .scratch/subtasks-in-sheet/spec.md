# Tasks: Subtasks in the Task's sheet

Status: ready-for-agent
**ADRs:** ADR-0001, ADR-0018, ADR-0021

## Problem Statement

A Task can become a Subtask in two places: "Add Subtask" in a row's context menu, and the "Parent" picker in the edit view. Neither one shows a Task's Subtasks. To see how a Task breaks down, the user scans the list for rows with its Title as a marker. Adding several Subtasks in a row means opening the New Subtask sheet again for each one.

Adding many top-level Tasks one after another is just as slow: each Add closes the sheet. The Quick Add keyboard puts a `#` the user never needs beside the space bar. The edit sheet is stuck at half height, so a long Task and its Subtasks don't fit.

## Solution

Like Todoist, a Task's sheet has a **Subtasks** section under its fields. This is the only place Subtasks are created. The header shows "Subtasks", a "Done/total" counter and a fold chevron. Below it are the Subtasks, drawn like list rows, and an "Add Subtask" row last.

- **Adding:** "Add Subtask" turns into an inline Quick Add field. Return adds the Subtask and stays ready for the next one.
- **Opening:** tapping a Subtask pushes its own sheet onto the stack, the same way a Blocker opens, and Back returns.
- **Changing:** Subtasks can be reordered by dragging, marked Done at their circle, and Rejected with a swipe.

The sheet can be pulled up to full screen, and swiping it down closes the whole stack. New Task keeps its sheet open after each Add, so Tasks can be entered back to back.

## User Stories

### Creating Subtasks

1. As a user, I want to create Subtasks only from the Task they belong to, so that there is one obvious place to break a Task down.
2. As a user, I want "Add Subtask" gone from the row context menu, so that the menu only plans, moves and Rejects.
3. As a user, I want the "Parent" picker gone from the edit view, so that a Task's place in the tree is set once, when it is created.
4. As a user, I want an "Add Subtask" row at the end of the Subtasks section, so that adding sits right below the Subtasks already there.
5. As a user, I want tapping "Add Subtask" to turn the row into a text field in place, so that I don't leave the Task's sheet.
6. As a user, I want that field to be Quick Add, so that `p1` and `@tag` set the new Subtask's Priority and Tags as I type.
7. As a user, I want Return to add the Subtask, show it above the field and keep the field focused, so that I can enter many Subtasks back to back.
8. As a user, I want Return on an empty field, or tapping elsewhere, to close the field without adding anything, so that I stop when I'm done.
9. As a user, I want a new Subtask to land at the end of its Parent's Subtasks, so that the order I type is the order I see.
10. As a user, I want a new Subtask to follow its top-level Task's Active or Backlog, so that I never have to set it.
11. As a user, I want a Subtask's own sheet to have a Subtasks section too, so that I can break a Task down to any depth.

### Seeing Subtasks

12. As a user, I want a Subtasks section in every Task's sheet, below its fields, so that I see how the Task breaks down where I edit it.
13. As a user, I want the section header to say "Subtasks" with a "Done/total" counter, so that I see the progress at a glance.
14. As a user, I want the counter hidden when the Task has no Subtasks, so that an empty section stays quiet.
15. As a user, I want the counter to count like the list's Parent marker (Done ones count, Rejected ones don't), so that both places agree.
16. As a user, I want a chevron in the header to fold and unfold the section, so that a long breakdown can get out of my way.
17. As a user, I want the section unfolded every time a sheet opens, so that I never miss Subtasks that are there.
18. As a user, I want folding to hide the Subtasks and "Add Subtask" together, so that a folded section is just its header.
19. As a user, I want only the direct Subtasks listed, so that each level shows one step of the breakdown.
20. As a user, I want the Open Subtasks listed in their list order, so that the section and the list agree on the order.
21. As a user, I want a Subtask I just marked Done to stay in the section, filled, until the Revert window ends, so that I can take it back the way I would in the list.
22. As a user, I want Rejected Subtasks never shown, so that the section only lists what I still plan to do.
23. As a user, I want each Subtask drawn like a list row (circle coloured by Priority, Title, faded Description, Tags, its own "Done/total" marker, the Blocked lock), so that it reads exactly like the list.
24. As a user, I want the Parent-Title marker left off rows in the section, so that it doesn't repeat the Task whose sheet I'm in.
25. As a user, I want the main list unchanged, with Subtask rows and their Parent's Title as a marker, so that only creating and browsing Subtasks moves.

### Acting on Subtasks

26. As a user, I want to tap a Subtask's circle to mark it Done, so that I can tick parts off without leaving the Parent.
27. As a user, I want to tap a pending Done Subtask's circle to Revert it, so that the circle works as it does in the list.
28. As a user, I want to swipe a Subtask row to Reject it, so that I can drop a part as quickly as in the list.
29. As a user on the web, I want a menu with only Reject on a Subtask row (right click or long press), so that I can Reject without swiping.
30. Replaced by `.scratch/quick-properties/spec.md`: Subtask rows get the same context menu as Task rows.
31. As a user, I want the "Task Done / Task Rejected" toast with Revert at the bottom of the sheet while it's open, so that I can see it and take a slip back.
32. As a user, I want Closing a Subtask that has Subtasks of its own to Close those too, so that nothing is left dangling, as in the list.
33. As a user, I want to drag Subtasks within the section to reorder them, so that their order can show which to do first.
34. As a user, I want that order to also show in the main list, so that there is one order, not two.
35. As a user, I want a Subtask to stay among its siblings while I drag it, so that dragging never changes its Parent.

### Opening Subtasks

36. As a user, I want tapping a Subtask row to open its sheet on top of the Parent's, so that I can edit it without losing my place.
37. As a user, I want Back to return to the Parent's sheet showing what was saved last, so that edits made above show below.
38. As a user, I want to open Subtasks and Blockers in any mix and depth, so that I can follow how my Tasks hang together.
39. As a user, I want a Subtask to open only while the Title on top isn't empty, so that no Task is left without a Title, as with Blockers.
40. As a user, I want opening a Subtask to leave the list behind unchanged, so that I come back to where I was.
41. As a user on the web, I want each opened Subtask to get its own address, with browser Back returning, so that it works like opening a Blocker.

### The sheet

42. As a user on iPhone, I want to pull the edit sheet's handle up to make it full screen, so that a long Task and its Subtasks fit.
43. As a user on iPhone, I want to pull the New Task sheet up to full screen too, so that both sheets behave alike.
44. As a user, I want swiping the sheet down to close the whole stack and show the Tasks list, so that one gesture gets me out.
45. As a user, I want swiping down from full screen to drop the sheet to half height first, so that the sheet works like every other iOS sheet.
46. As a user, I want the sheet to stay open while the top Task's Title is empty, so that no Task is left without a Title.

### New Task, back to back

47. As a user, I want Return in the New Task Title, or Add, to create the Task and keep the sheet open, so that I can enter many Tasks in a row.
48. As a user, I want the sheet cleared after each one (Title, Description, Priority, Tags) with the Title focused, so that the next Task starts fresh.
49. As a user, I want Cancel or swiping down to end the chain, so that I stop when I'm done.
50. As a user, I want every Task created in the chain to show in the list, so that I see what I added.

### Keyboard

51. As a user on iPhone and iPad, I want Quick Add fields to show a keyboard with `@` beside the space bar and no `#`, so that the Tag Shortcut is one tap away.
52. As a user, I want that keyboard to keep sentence capitalisation and autocorrection, so that Titles still read like sentences.
53. As a user of the web app on iPhone and iPad, I want the same keyboard in its Quick Add fields, so that both clients feel alike.

### Superseded

54. As a user, I want the stories this replaces marked superseded, so that the old specs don't contradict this one. These are, in `.scratch/tasks/spec.md`, story 20 (in its "under a Task" form) and story 41 (making a Subtask top-level), plus the context-menu "Add Subtask". In `.scratch/task-blocker-navigation/spec.md`, it is story 38's New Subtask.

## Implementation Decisions

- **Vocabulary.** No new terms. **Subtask**, **Parent** and **Blocker** cover it. Avoid "dependent Tasks", "child" and "checklist". The "Subtasks section" is UI, not a glossary term.
- **No re-parenting.** A Task's Parent is set only at creation.
  - Removed from the Tasks store, both bindings and both `TasksModel`s: setting a Parent (`set_parent`) and the Parent candidates query (`parent_candidates`), with their tests.
  - Their typed errors go too, unless another operation still uses them.
  - Kept: `create_subtask`, and the repair on read (an orphaned Subtask becomes top-level, a Parent cycle is cut). Sync can still produce both (ADR-0021).
- **New core queries (ADR-0001).** The Tasks store gains:
  - **Subtasks of a Task:** the Rows of its direct Subtasks, Open or pending Done, in list order, with the same markers as `rows`. This answers for any Task, even one in the list not shown (a Blocker can be). Both clients build the section from it.
  - **Move among siblings:** moves a Subtask before a sibling, or after its last sibling when none is given. It writes one `position` and never changes the `parent`. A Subtask moved after its last sibling lands below that sibling's own Subtasks, so each Subtask stays above its subtree. Moving before a Task that isn't a sibling is refused.
  - Both go through the Apple bindings and the wasm bindings.
- **Model stack.** `openBlocker(id)` becomes a general `open(id)` that pushes any Open Task, Blocker or Subtask, onto the sheet's stack. It keeps the same refusals: an empty Title on top, or a Closed or unknown Task. `back()` and closing the whole stack stay as they are. The existing call that opens a Task from a link or address, which resets the stack, keeps its own name so the two don't clash.
- **Model entry points.** Each client's `TasksModel` gains:
  - `subtasks(of:)`
  - `moveSubtask(_:before:)`
  - adding a Subtask from a Quick Add result under a Task, reusing `addSubtask`. It returns whether it added, and no longer selects or shows the new Subtask.

  Closing, Reverting and Rejecting reuse the existing `close`, `toggleDone` and `revert`.
- **Apple, edit sheet.**
  - The Parent picker and the context-menu entry go. The New Subtask sheet and its `parent` parameter are deleted.
  - The section is a `Section` in the form. Its header holds the title, the counter and a chevron that folds it with `@State`, starting unfolded every time.
  - The rows reuse the list's row view, with the Parent-Title marker turned off.
  - Each row has swipe to Reject and `onMove` among the section's rows. Tapping a row pushes it like a Blocker's `NavigationLink`.
  - "Add Subtask" switches to an inline Quick Add field. On submit it adds and keeps focus; on an empty submit or losing focus it switches back.
- **Apple, sheets.** Both the edit sheet and the New Task sheet get `.medium` and `.large` detents. The edit sheet keeps `interactiveDismissDisabled` while the top Title is empty.
- **Apple, toast.** While the edit sheet is open, the Close toast shows in the sheet's bottom safe area instead of the list's.
- **Chained New Task (both clients).** After Return or Add creates a Task, the sheet or dialog stays open and is reset (Title, Description, Priority P4, Tags) with the Title focused. Cancel, Esc or a swipe down closes it.
- **Keyboard.**
  - **Apple:** the Quick Add field switches from `.twitter` to `.emailAddress` (`space @ . return`). It sets sentence autocapitalisation and leaves autocorrection on, so the email keyboard's defaults don't apply.
  - **Web:** the Quick Add editor gets `inputmode="email"` and the matching autocapitalise and autocorrect settings.
- **Web, edit dialog.**
  - The Parent select goes, and the list row menu loses "Add Subtask". The New Subtask mode of the new Task dialog goes.
  - The Subtasks section is a fieldset-like block with the header, counter and fold button.
  - Its rows reuse the list's row rendering without the Parent marker. Each row has a menu with only Reject, and drag reordering reuses the list's row-drag behaviour, limited to the section.
  - Opening a Subtask pushes its address the same way opening a Blocker does (ADR-0018).
- **Order of work.**
  1. Core and bindings: the new queries, then removing re-parenting.
  2. Generalise the model stack.
  3. Build the Apple section.
  4. Add the sheets, chained New Task and the keyboard.
  5. Bring the web up to parity.

## Testing Decisions

- Tests check behaviour seen through a module's public interface, not how it's built.
- **Rust core (the main seam):** tests in the Tasks store's source file, beside the existing Subtask and moving tests.
  - **Subtasks query:** direct Subtasks only, Open and pending Done but not Rejected, in list order, with markers; it works for a Task in either list.
  - **Move among siblings:** moves before a sibling; moves after the last sibling, landing below its subtree; never changes the Parent; refuses a Task that isn't a sibling.
  - **Re-parenting gone:** no tests remain for it. The repair-on-read tests for orphans and cycles stay.
- **TasksModel, web (Vitest) and Apple (Swift Testing):** extend the existing Subtask and "opening Blockers" groups.
  - `open` pushes a Subtask, and a Blocker, to any depth. It refuses a Closed Task and an empty Title on top, and leaves `planning` unchanged.
  - Adding several Subtasks in a row keeps their order in `subtasks(of:)`.
  - Done, Revert and Reject from the section show up in `subtasks(of:)` and in the counter.
  - Reordering a Subtask shows in both `subtasks(of:)` and `tasks`.
  - The tests for Parent candidates and setting a Parent are deleted.
- **UI tests:** in the existing Tasks UI tests, replace any use of the Parent picker or the context-menu "Add Subtask" with the section's "Add Subtask".
- **Views:** check layout by eye with `make screenshot` on Apple, and the playwright-cli skill against the dev server on the web. Check the section, the fold, the inline field, the detents and the toast in the sheet.

## Out of Scope

- Moving an existing Task under another Task, or making a Subtask top-level.
- Dragging a Subtask out of its section or into another Task's.
- Remembering the fold state.
- Listing Closed Subtasks in the section after their Revert window ends.
- A custom keyboard or keyboard accessory bar.
- Changes to the main list rows, their markers or their reordering.
- A "+" button in the section header.

## Further Notes

- Builds on `.scratch/task-blocker-navigation/` (the sheet stack, autosave) and `.scratch/tasks/` issues 06 and 07 (Subtasks, order and moving).
- Removing re-parenting needs no ADR, because adding it back is easy.
- On iPad and Mac the sheet ignores detents, and the web dialog keeps its size.
