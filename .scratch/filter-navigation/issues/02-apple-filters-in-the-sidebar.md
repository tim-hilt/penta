# 02: Apple: Filters in the Contexts sidebar

Spec: .scratch/filter-navigation/spec.md
**ADRs:** ADR-0025

**What to build:** On iPad and Mac, Tasks is a foldable section in the Contexts sidebar: a "Filters" row (the Filters list), then every Filter in the Filters list's order, each with how many Tasks it matches (nothing at 0). It starts unfolded at every launch. Rows can't be reordered by dragging. The iPad opens with the sidebar; a narrow window or a folded sidebar gives 01's stack. The Mac's segmented control goes; the Sort menu stays in the toolbar on a Filter. The last list is selected again at launch. Spec stories 15–27.

**Blocked by:** 01

**Status:** done

- [x] Tasks is a `TabSection` (header folds only) with a "Filters" tab, then one tab per Filter in order, badged with its count, none at 0
- [x] No tab reorder customization; fold state not stored, starts unfolded
- [x] iPad defaults to the sidebar placement
- [x] In the compact tab bar Tasks is a single tab with 01's stack; Filter tabs are sidebar-only (`defaultVisibility(.hidden, for: .tabBar)` doesn't hide them on iPhone, so the section is left out at compact width)
- [x] The Mac's segmented `TasksBar` is removed
- [x] Selection follows the model: picking a row shows that list; a Deleted Filter falls back to "Filters"
- [x] A UI test picks a Filter row in the sidebar (Mac or iPad)
- [x] `make screenshot SCREEN=tasks` reviewed on mac, ipad and iphone

## Comments

Review: every Tasks tab (Filters and each Filter) shows the one stack rooted at the Filters list, so a folded iPad sidebar (only the Tasks tab) still has "‹ Filters"; `testAFilterLeadsBackToTheFiltersListWithTheSidebarFolded` covers it.
