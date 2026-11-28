# 11: Chained New Task and keyboard on the web

Spec: .scratch/subtasks-in-sheet/spec.md
**ADRs:** none

**What to build:** In the web app, the New Task dialog stays open after Enter or Add, cleared and ready for the next Task. On iPhone and iPad, Quick Add fields show the same keyboard as the Apple app.

**Blocked by:** None (can start immediately)

**Status:** done

- [x] Enter in the New Task Title, or Add, creates the Task and keeps the dialog open, cleared (Title, Description, Priority P4, Tags) with the Title focused; Cancel or Esc ends it
- [x] Each Task created in the chain shows in the list
- [x] The Quick Add editor has `inputmode="email"` with sentence autocapitalisation and autocorrection on
- [x] Checked by eye with the playwright-cli skill
