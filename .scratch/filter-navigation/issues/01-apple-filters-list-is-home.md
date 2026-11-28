# 01: Apple: the Filters list as Tasks' home

Spec: .scratch/filter-navigation/spec.md
**ADRs:** ADR-0025

**What to build:** On iPhone and iPad, the Tasks Context is a stack rooted at the Filters list; tapping a Filter pushes its Tasks with a "‹ Filters" back button, and tapping the Tasks tab again pops back. At launch each Device opens its last list (pushed over the Filters list), else the Filters list. When the shown Filter is Deleted, here or by Sync, the Filters list is shown and the stack pops. A `pkm://` link to a Task opens it over the shown Filter if it shows the Task, else over the first Filter in order that does. The title menu goes; until 02 the iPad uses this layout at every width. Spec stories 1–2, 8–14, 34–38.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] The Tasks model has no bar: the shown list is the Filters list or a Filter, always pushed over the Filters list
- [ ] Launch opens the last list if it still exists, else the Filters list (no "first Favorite" fallback)
- [ ] Deleting the shown Filter (locally or through Sync) shows the Filters list
- [ ] A link's home Filter: the shown one if it shows the Task, else the first in order that does
- [ ] The title menu (`tasksTitleMenu`) is removed; a Filter's title is its Title; the Sort menu stays on a Filter
- [ ] Re-tapping the Tasks tab pops to the Filters list
- [ ] `TasksModelTests` cover launch, Deleted fallback and link home; the bar/Favorite navigation tests are replaced
- [ ] A UI test: Filters list → Filter → "‹ Filters"; the title-menu UI tests are replaced
- [ ] `make screenshot SCREEN=tasks` reviewed on iphone and ipad
