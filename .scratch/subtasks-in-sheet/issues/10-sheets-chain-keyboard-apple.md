# 10: Sheets, chained New Task and keyboard on Apple

Spec: .scratch/subtasks-in-sheet/spec.md
**ADRs:** none

**What to build:** On iPhone, the edit sheet and the New Task sheet can be pulled up to full screen. Swiping the edit sheet down closes the whole stack, unless the Title on top is empty. New Task stays open after Return or Add, cleared and ready for the next Task. Quick Add fields show a keyboard with `@` beside the space bar and no `#`.

**Blocked by:** None (can start immediately)

**Status:** done

- [x] Both sheets have `.medium` and `.large` detents
- [x] Swiping the edit sheet down closes the whole stack and shows the list; it stays locked while the top Title is empty
- [x] Return in the New Task Title, or Add, creates the Task and keeps the sheet open, cleared (Title, Description, Priority P4, Tags) with the Title focused; Cancel or swiping down ends it
- [x] Each Task created in the chain shows in the list
- [x] Quick Add fields use the `.emailAddress` keyboard with sentence autocapitalisation and autocorrection on
- [x] Checked with `make screenshot DEVICE=iphone`
