# 02: Apple: Filters in the Contexts sidebar

Spec: .scratch/filter-navigation/spec.md
**ADRs:** ADR-0025

**What to build:** On iPad and Mac, Tasks is a foldable section in the Contexts sidebar: a "Filters" row (the Filters list), then every Filter in the Filters list's order, each with how many Tasks it matches (nothing at 0). It starts unfolded at every launch. Rows can't be reordered by dragging. The iPad opens with the sidebar; a narrow window or a folded sidebar gives 01's stack. The Mac's segmented control goes; the Sort menu stays in the toolbar on a Filter. The last list is selected again at launch. Spec stories 15–27.

**Blocked by:** 01

**Status:** ready-for-agent

- [ ] Tasks is a `TabSection` (header folds only) with a "Filters" tab, then one tab per Filter in order, badged with its count, none at 0
- [ ] No tab reorder customization; fold state not stored, starts unfolded
- [ ] iPad defaults to the sidebar placement
- [ ] In the compact tab bar Tasks is a single tab with 01's stack; Filter tabs are sidebar-only (verify `defaultVisibility(.hidden, for: .tabBar)` on the target OS, else switch content by size class)
- [ ] The Mac's segmented `TasksBar` is removed
- [ ] Selection follows the model: picking a row shows that list; a Deleted Filter falls back to "Filters"
- [ ] A UI test picks a Filter row in the sidebar (Mac or iPad)
- [ ] `make screenshot SCREEN=tasks` reviewed on mac, ipad and iphone
