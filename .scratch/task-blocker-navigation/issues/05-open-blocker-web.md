# 05: Open a Blocker from the edit view (web)

Spec: .scratch/task-blocker-navigation/spec.md
**ADRs:** ADR-0018

**What to build:** In the web app each Blocker chip has two controls: its title opens the Blocker and its × removes it; a Closed Blocker has only the ×. Opening a Blocker shows its edit view in the dialog, to any depth, at its own Task address with its own history entry. The dialog's Back button and browser Back return to the previous Task, showing its latest saved state. While the Title on top is empty, Blockers can't be opened, Back is disabled, and browser Back is caught by putting the Task's address back. Done closes the whole stack and returns to the list's address, leaving no Task entries ahead in history. The list behind stays where it was, even when a Blocker is on the other list.

**Blocked by:** 03

**Status:** done

- [x] The TasksModel's edited Task becomes a stack: opening a Blocker pushes it, Back pops, closing empties it; `open(id)` from an address still resets it to one Task and shows its list
- [x] Opening is refused for a Closed Blocker and while the Title on top is empty (Vitest)
- [x] Opening a Blocker on the other list leaves `planning` unchanged (Vitest)
- [x] After Back, the previous Task shows its latest saved state (Vitest)
- [x] Chips: a title button to open (Open Blockers only) and a × to remove, each with its own accessible label
- [x] Each opened Blocker pushes its Task address; the dialog's Back and browser Back pop it
- [x] While the Title on top is empty, a `popstate` puts the Task's address back and the dialog's Back is disabled
- [x] Done returns to the list's address the first Task was opened from
- [x] Reloading at an opened Blocker's address shows that Task
- [x] Checked by eye with the playwright-cli skill against the dev server
- [x] `make check` passes
