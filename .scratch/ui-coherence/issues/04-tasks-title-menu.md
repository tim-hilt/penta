# 04: Tasks: the Filter's Title with a menu of Favorites

Spec: .scratch/ui-coherence/spec.md
**ADRs:** ADR-0025

**What to build:** On iPhone and iPad the Tasks first screen has the shown Filter's Title as a large title, or "Filters" on the Filters list. Tapping the title opens a menu with the Favorites in Filter order, the shown one checked, then a divider and "Filters". This replaces the bar of chips at the bottom, which now holds only the tab bar and the "+"; the Revert toast sits above the "+" row. A Filter opened from the Filters list is still pushed with its Title; Sort stays in the toolbar before Settings. The Mac keeps its segmented control in the toolbar. Spec stories 42–52.

**Blocked by:** 01

**Status:** done

- [x] A `toolbarTitleMenu` on the Tasks first screen lists the Favorites, a divider and "Filters"; picking sets the shown list as the chips did; no Tasks model change
- [x] The title is the shown Filter's Title, "Filters" on the Filters list
- [x] The chip bar and its bottom inset are gone on iOS; the scroll-past room for the "+" remains
- [x] The Revert toast never hides the "+" or the tab bar
- [x] The Mac toolbar's segmented control is unchanged
- [x] `TasksUITests` drive switching through the title menu (identifier `tasks-lists`) and opening Filters
- [x] `make screenshot SCREEN=tasks` reviewed on iphone and ipad

Note: the title is inline on iPhone and iPad, not large: `toolbarTitleMenu` opens only from an inline title (a tap or long press on the expanded large title did nothing). The `tasks-lists` identifier sits on the menu's Picker; the UI tests tap the nav bar's title button.
