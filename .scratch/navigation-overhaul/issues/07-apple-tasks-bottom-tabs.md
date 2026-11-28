# 07: Active/Backlog bottom tabs (Apple)

Spec: .scratch/navigation-overhaul/spec.md
**ADRs:** none

**What to build:** On iPhone and iPad, Active and Backlog are tabs in a bottom bar of the Tasks Context. The top bar is slim, with only the sidebar button and no title, and the list scrolls under it. The "+" floats above the tabs and the Revert toast shows above them. The Mac keeps the segmented control in its toolbar.

**Blocked by:** 05

**Status:** done

- [x] Switching tabs switches the model's planning and the empty state text
- [x] "+" and the Revert toast never cover the tabs
- [x] `TasksUITests` switch lists via the tabs
- [x] `make screenshot` checked on iphone (light) and ipad (Dark mode); the Mac code is unchanged, its capture fails here (no screen-capture access)

Note: the bottom bar holds the segmented picker, not tab buttons: those showed icons only, with no visible selection.
